use std::thread;
use std::time::{Duration, Instant};

use amane::{
    Audio, Battery, Bluetooth, Brightness, Center, Color, Full, Layer, LayerWindow, Monitor,
    Padding, Parent, Rectangle, Row, Service, Shadow, Text, Vertical, Weight, children,
};

use crate::fonts;
use crate::settings::Settings;
use crate::theme;

const SHOW_DURATION: Duration = Duration::from_millis(1800);
const POLL_INTERVAL: Duration = Duration::from_millis(120);
const WIDTH: f32 = 250.0;
const HEIGHT: f32 = 52.0;

#[derive(Clone, PartialEq)]
pub enum OsdKind {
    Volume { level: u8, muted: bool },
    Mic { level: u8, muted: bool },
    Brightness { level: u8 },
    Battery { percent: u8, charging: bool },
    Bluetooth { name: String, connected: bool },
    Message { icon: &'static str, text: String },
}

pub struct Osd {
    pub active: Option<OsdKind>,
    pub until: Option<Instant>,
}

impl Service for Osd {
    fn new() -> Self {
        Self {
            active: None,
            until: None,
        }
    }

    fn listen() {
        // seed initial values so startup never flashes spurious OSDs
        let mut last_vol = {
            let a = Audio::read();
            (a.volume(), a.muted())
        };
        let mut last_mic = {
            let a = Audio::read();
            (a.microphone_volume(), a.microphone_muted())
        };
        let mut last_bri = Brightness::read().percent();
        let mut last_bat = {
            let b = Battery::read();
            (b.present(), b.charging(), b.percent())
        };
        let mut last_bt: Vec<(String, bool)> = Bluetooth::read()
            .devices()
            .iter()
            .map(|d| (d.name().to_string(), d.connected()))
            .collect();

        loop {
            thread::sleep(POLL_INTERVAL);

            if !Settings::read().flag("osd_enabled") {
                continue;
            }

            let cur_vol = {
                let a = Audio::read();
                (a.volume(), a.muted())
            };
            if cur_vol != last_vol {
                last_vol = cur_vol;
                show(OsdKind::Volume {
                    level: cur_vol.0,
                    muted: cur_vol.1,
                });
            }

            let cur_mic = {
                let a = Audio::read();
                (a.microphone_volume(), a.microphone_muted())
            };
            if cur_mic != last_mic {
                last_mic = cur_mic;
                show(OsdKind::Mic {
                    level: cur_mic.0,
                    muted: cur_mic.1,
                });
            }

            let bri = Brightness::read();
            if bri.present() && bri.percent() != last_bri {
                last_bri = bri.percent();
                show(OsdKind::Brightness { level: last_bri });
            }

            let bat = Battery::read();
            let cur_bat = (bat.present(), bat.charging(), bat.percent());
            if cur_bat.0 && (cur_bat.1 != last_bat.1 || (cur_bat.2 <= 15 && last_bat.2 > 15)) {
                show(OsdKind::Battery {
                    percent: cur_bat.2,
                    charging: cur_bat.1,
                });
            }
            last_bat = cur_bat;

            let cur_bt: Vec<(String, bool)> = Bluetooth::read()
                .devices()
                .iter()
                .map(|d| (d.name().to_string(), d.connected()))
                .collect();
            for (name, connected) in &cur_bt {
                let prev = last_bt
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, c)| *c)
                    .unwrap_or(false);
                if *connected != prev {
                    show(OsdKind::Bluetooth {
                        name: name.clone(),
                        connected: *connected,
                    });
                }
            }
            last_bt = cur_bt;

            let expired = Self::read()
                .until
                .is_some_and(|deadline| Instant::now() >= deadline);
            if expired {
                let mut osd = Self::write();
                osd.active = None;
                osd.until = None;
            }
        }
    }
}

pub fn show(kind: OsdKind) {
    let mut osd = Osd::write();
    osd.active = Some(kind);
    osd.until = Some(Instant::now() + SHOW_DURATION);
}

pub fn view(_monitor: &Monitor) -> LayerWindow {
    let active = Osd::read().active.clone();

    let Some(kind) = active else {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .align_vertical(Vertical::Bottom)
            .layer(Layer::Overlay)
            .space(amane::Zone::Ignore)
            .namespace("amane-osd")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    };

    let theme = theme::current();

    let (icon, label, value, color) = match kind {
        OsdKind::Volume { level, muted } => {
            let ic = if muted || level == 0 {
                "󰖁"
            } else if level < 33 {
                "󰕿"
            } else if level < 66 {
                "󰖀"
            } else {
                "󰕾"
            };
            let txt = if muted {
                String::from("Muted")
            } else {
                format!("{level}%")
            };
            (
                ic,
                txt,
                Some(if muted { 0.0 } else { f32::from(level) / 100.0 }),
                if muted { theme.muted_text } else { theme.accent },
            )
        }
        OsdKind::Mic { level, muted } => (
            if muted { "󰍭" } else { "󰍬" },
            if muted {
                String::from("Mic Muted")
            } else {
                format!("Mic {level}%")
            },
            Some(if muted { 0.0 } else { f32::from(level) / 100.0 }),
            if muted { theme.danger } else { theme.accent },
        ),
        OsdKind::Brightness { level } => (
            if level < 35 { "󰃞" } else if level < 70 { "󰃟" } else { "󰃠" },
            format!("{level}%"),
            Some(f32::from(level) / 100.0),
            theme.accent,
        ),
        OsdKind::Battery { percent, charging } => (
            if charging { "󰚥" } else { "󰁺" },
            if charging {
                format!("Charging {percent}%")
            } else {
                format!("Battery {percent}%")
            },
            Some(f32::from(percent) / 100.0),
            if charging { theme.success } else { theme.danger },
        ),
        OsdKind::Bluetooth { name, connected } => (
            if connected { "󰂱" } else { "󰂲" },
            if connected {
                format!("{name} connected")
            } else {
                format!("{name} disconnected")
            },
            None,
            if connected { theme.accent } else { theme.muted_text },
        ),
        OsdKind::Message { icon, text } => (icon, text, None, theme.accent),
    };

    let bg = if theme.light {
        theme::with_opacity(theme.background, 0.82)
    } else {
        Color::rgba(0x16, 0x16, 0x22, 224)
    };
    let border = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 28)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 34)
    };

    let glyph = Text::new(icon)
        .size(18.0)
        .font(fonts::NERD)
        .tight()
        .color(color);

    let pill_content = if let Some(progress) = value {
        let track_w = 132.0;
        let fill_w = (track_w * progress.clamp(0.0, 1.0)).max(if progress > 0.0 { 4.0 } else { 0.0 });
        let bar = Rectangle::new()
            .width(track_w)
            .height(6.0)
            .radius(Full)
            .fill(theme::with_opacity(theme.border, 0.7))
            .clip()
            .child(
                Rectangle::new()
                    .width(fill_w)
                    .height(6.0)
                    .radius(Full)
                    .fill(color),
            );
        let pct = Rectangle::new()
            .width(44.0)
            .height(20.0)
            .align_child(amane::End, Center)
            .child(
                Text::new(label)
                    .size(12.0)
                    .font(fonts::BODY)
                    .weight(Weight::SemiBold)
                    .color(theme.text),
            );
        Row::new(children![glyph, bar, pct])
            .gap(12.0)
            .align(Center)
    } else {
        let text = Text::new(label)
            .size(13.0)
            .font(fonts::BODY)
            .weight(Weight::Medium)
            .color(theme.text)
            .elide();
        Row::new(children![glyph, text]).gap(10.0).align(Center)
    };

    let pill = Rectangle::new()
        .width(WIDTH)
        .height(HEIGHT)
        .radius(Full)
        .fill(bg)
        .border(1.0, border)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.36)
                .blur(20.0)
                .offset(0.0, 6.0),
        )
        .padding(Padding {
            top: 0.0,
            right: 18.0,
            bottom: 0.0,
            left: 18.0,
        })
        .align_child(Center, Center)
        .child(pill_content);

    let bottom_margin = if Settings::read().flag("dock_enabled") {
        92
    } else {
        48
    };

    LayerWindow::new()
        .width(WIDTH + 40.0)
        .height(HEIGHT + 24.0)
        .align_vertical(Vertical::Bottom)
        .margin(amane::Margin {
            top: 0,
            right: 0,
            bottom: bottom_margin,
            left: 0,
        })
        .layer(Layer::Overlay)
        .space(amane::Zone::Ignore)
        .namespace("amane-osd")
        .click_through()
        .visible(true)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .child(pill),
        )
}

pub fn ipc(arguments: &[String]) -> String {
    let text = arguments.join(" ");
    if !text.is_empty() {
        show(OsdKind::Message {
            icon: "󰋼",
            text,
        });
    }
    String::from("ok")
}
