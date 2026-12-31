use std::fs;
use std::path::PathBuf;
use std::process::Command;

use amane::Service;

#[derive(Clone, Debug, PartialEq)]
pub struct AudioSink {
    pub name: String,
    pub description: String,
    pub active: bool,
}

pub struct NotchHardware {
    pub kbd_device: Option<String>,
    pub kbd_value: u32,
    pub kbd_max: u32,
    pub sinks: Vec<AudioSink>,
}

impl Service for NotchHardware {
    fn new() -> Self {
        let (kbd_device, kbd_value, kbd_max) = read_kbd_backlight();
        Self {
            kbd_device,
            kbd_value,
            kbd_max,
            sinks: read_sinks(),
        }
    }

    fn listen() {}
}

pub fn refresh() {
    let (_, kbd_value, kbd_max) = read_kbd_backlight();
    let sinks = read_sinks();

    let mut hw = NotchHardware::write();
    hw.kbd_value = kbd_value;
    hw.kbd_max = kbd_max;
    hw.sinks = sinks;
}

pub fn refresh_sinks() {
    let sinks = read_sinks();
    NotchHardware::write().sinks = sinks;
}

pub fn set_kbd_backlight(value: u32) {
    let (device, max) = {
        let hw = NotchHardware::read();
        let Some(dev) = hw.kbd_device.clone() else {
            return;
        };
        (dev, hw.kbd_max.max(1))
    };

    let clamped = value.min(max);
    if NotchHardware::read().kbd_value == clamped {
        return;
    }

    NotchHardware::write().kbd_value = clamped;

    // brightnessctl talks through systemd-logind so no root is required
    let cmd = format!("brightnessctl -d '{device}' set {clamped} >/dev/null 2>&1");
    amane::spawn(&cmd);
}

pub fn set_default_sink(name: &str) {
    if name.contains('\'') {
        return;
    }

    {
        let mut hw = NotchHardware::write();
        for sink in &mut hw.sinks {
            sink.active = sink.name == name;
        }
    }

    amane::spawn(&format!("pactl set-default-sink '{name}' >/dev/null 2>&1"));
}

pub fn toggle_scratchpad() {
    amane::spawn("hyprctl dispatch togglespecialworkspace magic >/dev/null 2>&1");
}

pub fn open_downloads() {
    amane::spawn("xdg-open \"$HOME/Downloads\" >/dev/null 2>&1");
}

fn find_kbd_device() -> Option<(String, PathBuf)> {
    let entries = fs::read_dir("/sys/class/leds").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.contains("kbd_backlight") {
            return Some((name, entry.path()));
        }
    }
    None
}

fn read_kbd_backlight() -> (Option<String>, u32, u32) {
    let Some((name, path)) = find_kbd_device() else {
        return (None, 0, 0);
    };

    let value = fs::read_to_string(path.join("brightness"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let max = fs::read_to_string(path.join("max_brightness"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(3)
        .max(1);

    (Some(name), value.min(max), max)
}

fn read_sinks() -> Vec<AudioSink> {
    let default_sink = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default();

    let Ok(output) = Command::new("pactl").args(["list", "sinks"]).output() else {
        return Vec::new();
    };

    let text = String::from_utf8_lossy(&output.stdout);
    let mut sinks = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_desc: Option<String> = None;

    let flush = |sinks: &mut Vec<AudioSink>,
                 name: &mut Option<String>,
                 desc: &mut Option<String>| {
        if let Some(n) = name.take() {
            let description = desc
                .take()
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| n.clone());
            sinks.push(AudioSink {
                active: n == default_sink,
                name: n,
                description,
            });
        } else {
            desc.take();
        }
    };

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Sink #") {
            flush(&mut sinks, &mut current_name, &mut current_desc);
        } else if let Some(rest) = trimmed.strip_prefix("Name:") {
            current_name = Some(rest.trim().to_string());
        } else if let Some(rest) = trimmed.strip_prefix("Description:") {
            current_desc = Some(rest.trim().to_string());
        }
    }
    flush(&mut sinks, &mut current_name, &mut current_desc);

    sinks
}
