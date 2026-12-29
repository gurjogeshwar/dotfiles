use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use amane::Service;

#[derive(Clone, Debug, PartialEq)]
pub struct TrayItem {
    pub service: String,
    pub label: String,
    pub icon_glyph: &'static str,
}

pub struct Tray {
    pub items: Vec<TrayItem>,
}

impl Service for Tray {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    // Watches org.kde.StatusNotifierWatcher (RegisteredStatusNotifierItems) via gdbus
    fn listen() {
        let Ok(mut child) = Command::new("gdbus")
            .args([
                "monitor",
                "--session",
                "--dest",
                "org.kde.StatusNotifierWatcher",
                "--object-path",
                "/StatusNotifierWatcher",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };

        let Some(stdout) = child.stdout.take() else {
            return;
        };

        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else {
                break;
            };
            if line.contains("StatusNotifierItemRegistered")
                || line.contains("StatusNotifierItemUnregistered")
            {
                refresh();
            }
        }
    }
}

pub fn refresh() {
    let raw = amane::output(
        "gdbus call --session --dest org.kde.StatusNotifierWatcher --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems 2>/dev/null",
    );
    let mut items = Vec::new();
    for token in raw.split('\'') {
        if token.contains('/') || token.starts_with(':') || token.contains("org.") {
            let label = token
                .rsplit('/')
                .next()
                .unwrap_or(token)
                .trim()
                .to_string();
            if label.is_empty() || label.contains(' ') {
                continue;
            }
            items.push(TrayItem {
                service: token.to_string(),
                icon_glyph: "󰀻",
                label,
            });
        }
    }
    if Tray::read().items != items {
        Tray::write().items = items;
    }
}

pub fn activate(service: &str) {
    let (bus, path) = match service.split_once('/') {
        Some((b, p)) => (b, format!("/{p}")),
        None => (service, String::from("/StatusNotifierItem")),
    };
    let escaped_bus = bus.replace('\'', "");
    let escaped_path = path.replace('\'', "");
    amane::spawn(&format!(
        "gdbus call --session --dest '{escaped_bus}' --object-path '{escaped_path}' --method org.kde.StatusNotifierItem.Activate 0 0"
    ));
}
