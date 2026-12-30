use std::cell::RefCell;

use amane::{
    Audio, Battery, Bluetooth, Button, Center, Color, End, Full, Image, Link, Memory, Network,
    Notifications, Padding, Parent, Pointer, Rectangle, Row, Scroll, Service, Stack, Text, Weight,
    Widget, children,
};

use super::{pill, ring};
use crate::clock::Clock;
use crate::fonts;
use crate::motion::{self, Glide};
use crate::overlay::{Overlay, utility::Page};
use crate::recorder;
use crate::settings::Settings;
use crate::theme::{self, Theme};
use crate::toggles::Toggles;
use crate::tray::{self, Tray, TrayItem};
use crate::tray_menu;

// nerd font glyphs matching lickintosh StatusArea.qml
const MEMORY_ICON: &str = "󰍛";
const WIFI_OFF: &str = "󰖪";
const WIFI_WIRED: &str = "󰈀";
const WIFI_1: &str = "󰤟";
const WIFI_2: &str = "󰤢";
const WIFI_3: &str = "󰤥";
const WIFI_4: &str = "󰤨";
const BT_ON: &str = "󰂯";
const BT_CONNECTED: &str = "󰂱";
const BT_OFF: &str = "󰂲";
const RECORDING_DOT: &str = "\u{f0765}";

const RING_SIZE: f32 = 20.0;
const RING_THICKNESS: f32 = 2.6;

// wheel step for volume scrolling
const STEP: i32 = 5;

// sleek macOS menu bar right spacing
const EDGE: f32 = 10.0;

// milliseconds the recording pill takes to open and close when the notch is disabled
const RECORDING_DURATION: u64 = 420;

thread_local! {
    static RECORDING: RefCell<Option<(Glide, String)>> = const { RefCell::new(None) };
}

// right-side status area ported from lickintosh's StatusArea.qml
pub fn view(theme: &Theme, width: f32) -> Row {
    let settings = Settings::read();

    let show_notch = settings.flag("bar_notch");
    let show_audio = settings.flag("bar_audio");
    let show_battery = settings.flag("bar_battery");
    let show_memory = settings.flag("bar_memory");
    let show_bluetooth = settings.flag("bar_bluetooth");
    let show_wifi = settings.flag("bar_wifi");
    let show_cc = settings.flag("bar_control_center");
    let show_clock = settings.flag("bar_clock");
    let show_badge = settings.flag("bar_notif_badge");
    let show_tray = settings.flag("bar_tray");
    let show_seconds = settings.flag("clock_seconds");

    drop(settings);

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    // when the notch is off, keep the recording indicator visible here
    if !show_notch
        && let Some(rec) = recording_pill(theme)
    {
        items.push(Box::new(rec));
    }

    if show_audio {
        items.push(Box::new(volume(theme)));
    }

    {
        let toggles = Toggles::read();
        if toggles.keep_awake {
            items.push(Box::new(icon_button("󰅶", 14.0, theme.accent, |_| {
                crate::toggles::toggle_keep_awake();
            })));
        }
        if toggles.night_shift {
            items.push(Box::new(icon_button("󰖔", 14.0, theme.accent, |_| {
                crate::toggles::toggle_night_shift();
            })));
        }
    }

    let tray_items: Vec<TrayItem> = Tray::read().items.iter().take(4).cloned().collect();
    for (idx, item) in tray_items.iter().enumerate() {
        let on_click = {
            let item = item.clone();
            let right_offset = 210 + ((tray_items.len().saturating_sub(1 + idx)) as i32) * 34;
            move |button: Button| match button {
                Button::Right => {
                    if let Some(menu_path) = &item.menu_path {
                        tray_menu::toggle(
                            item.service.clone(),
                            menu_path.clone(),
                            item.label.clone(),
                            right_offset,
                        );
                    } else if item.has_context_menu {
                        tray::context_menu(&item.service);
                    } else if item.has_activate {
                        tray::activate(&item.service);
                    }
                }
                _ => {
                    if !item.item_is_menu && item.has_activate {
                        tray_menu::close();
                        tray::activate(&item.service);
                    } else if let Some(menu_path) = &item.menu_path {
                        tray_menu::toggle(
                            item.service.clone(),
                            menu_path.clone(),
                            item.label.clone(),
                            right_offset,
                        );
                    } else if item.has_context_menu {
                        tray::context_menu(&item.service);
                    } else {
                        tray::activate(&item.service);
                    }
                }
            }
        };

        if let Some(icon_path) = item.icon_path.clone() {
            items.push(Box::new(
                Rectangle::new()
                    .width(22.0)
                    .height(24.0)
                    .cursor(Pointer)
                    .on_click(on_click)
                    .align_child(Center, Center)
                    .child(
                        Rectangle::new()
                            .width(16.0)
                            .height(16.0)
                            .fill(Image::contain(icon_path)),
                    ),
            ));
        } else {
            items.push(Box::new(icon_button(
                item.icon_glyph,
                13.0,
                theme.secondary_text,
                on_click,
            )));
        }
    }

    if show_battery
        && let Some(battery) = battery(theme)
    {
        items.push(Box::new(battery));
    }

    if show_memory {
        items.push(Box::new(memory(theme)));
    }

    if show_bluetooth {
        items.push(Box::new(bluetooth(theme)));
    }

    if show_wifi {
        items.push(Box::new(wifi(theme)));
    }

    if show_cc {
        items.push(Box::new(control_center_button(theme)));
    }

    // show clock + notification badge like lickintosh's StatusArea;
    // when the notch is off, center.rs draws the clock instead
    if show_clock && show_notch {
        items.push(Box::new(clock_with_badge(theme, show_seconds, show_badge)));
    } else if show_tray {
        items.push(Box::new(notif_button(theme, show_badge)));
    }

    items.push(Box::new(Rectangle::new().width(EDGE).height(1.0)));

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(12.0)
        .justify(End)
        .align(Center)
}

fn volume(theme: &Theme) -> Rectangle {
    let audio = Audio::read();
    let level = audio.volume();
    let muted = audio.muted();

    let icon = volume_icon(level, muted);
    let icon_color = if muted { theme.muted_text } else { theme.text };

    let mut parts: Vec<Box<dyn Widget>> = vec![Box::new(
        Text::new(icon)
            .size(15.0)
            .font(fonts::NERD)
            .tight()
            .color(icon_color),
    )];

    let mut width = 18.0;

    if !muted && level > 0 {
        let text = format!("{level}%");
        width += 5.0 + pill::text_width(&text, 12.0);
        parts.push(Box::new(
            Text::new(text)
                .size(12.0)
                .font(fonts::BODY)
                .weight(Weight::Medium)
                .color(theme.text),
        ));
    }

    Rectangle::new()
        .width(width)
        .height(24.0)
        .cursor(Pointer)
        .on_scroll(scroll_volume)
        .on_click(|button| match button {
            Button::Right => Overlay::toggle_control_center(),
            _ => Audio::toggle_mute(),
        })
        .align_child(Center, Center)
        .child(Row::new(parts).gap(5.0).align(Center))
}

fn volume_icon(volume: u8, muted: bool) -> &'static str {
    if muted || volume == 0 {
        "󰖁"
    } else if volume < 33 {
        "󰕿"
    } else if volume < 66 {
        "󰖀"
    } else {
        "󰕾"
    }
}

// Authentic macOS horizontal battery capsule with live charge fill + tiny nub
fn battery(theme: &Theme) -> Option<Row> {
    let battery = Battery::read();

    if !battery.present() {
        return None;
    }

    let percent = battery.percent();
    let charging = battery.charging();

    let fill_color = if charging {
        Color::rgb(0x30, 0xd1, 0x58)
    } else if percent <= 20 {
        Color::rgb(0xff, 0x45, 0x3a)
    } else {
        theme.text
    };

    let body_w = 22.0;
    let body_h = 11.0;
    let inner_w = (body_w - 4.0) * (f32::from(percent) / 100.0).clamp(0.08, 1.0);

    let outline = Rectangle::new()
        .width(body_w)
        .height(body_h)
        .radius(3.0)
        .border(1.0, theme::with_opacity(theme.text, 0.55))
        .padding(Padding {
            top: 2.0,
            right: 2.0,
            bottom: 2.0,
            left: 2.0,
        })
        .align_child(amane::Start, Center)
        .child(
            Rectangle::new()
                .width(inner_w)
                .height(body_h - 4.0)
                .radius(1.5)
                .fill(fill_color),
        );

    let nub = Rectangle::new()
        .width(2.0)
        .height(4.5)
        .radius(1.0)
        .fill(theme::with_opacity(theme.text, 0.55));

    let glyph = Row::new(children![outline, nub]).gap(1.5).align(Center);

    let text = Text::new(format!("{percent}%"))
        .size(11.5)
        .font(fonts::BODY)
        .weight(Weight::Medium)
        .color(theme.text);

    Some(Row::new(children![text, glyph]).gap(5.0).align(Center))
}

// Iconic macOS two-toggle-sliders Control Center button
fn control_center_button(theme: &Theme) -> Rectangle {
    let fg = theme::with_opacity(theme.text, 0.92);
    let dim = theme::with_opacity(theme.text, 0.35);

    let top_row = Rectangle::new()
        .width(14.0)
        .height(6.0)
        .radius(Full)
        .border(1.0, dim)
        .align_child(amane::Start, Center)
        .child(Rectangle::new().width(6.0).height(6.0).radius(Full).fill(fg));

    let bot_row = Rectangle::new()
        .width(14.0)
        .height(6.0)
        .radius(Full)
        .fill(fg)
        .align_child(End, Center)
        .child(
            Rectangle::new()
                .width(4.5)
                .height(4.5)
                .radius(Full)
                .fill(Color::rgb(0x18, 0x18, 0x18)),
        );

    Rectangle::new()
        .width(22.0)
        .height(22.0)
        .cursor(Pointer)
        .on_click(|_| Overlay::toggle_control_center())
        .align_child(Center, Center)
        .child(amane::Column::new(children![top_row, bot_row]).gap(2.0).align(Center))
}

fn memory(theme: &Theme) -> Row {
    let memory = Memory::read();
    let usage = f32::from(memory.percent()) / 100.0;

    let color = if usage < 0.5 {
        theme.success
    } else if usage < 0.8 {
        theme.accent
    } else {
        theme.danger
    };

    let ring = ring::view(RING_SIZE, RING_THICKNESS, usage, color, theme.border);
    let icon = Rectangle::new()
        .width(RING_SIZE)
        .height(RING_SIZE)
        .align_child(Center, Center)
        .child(Text::new(MEMORY_ICON).size(9.0).font(fonts::MATERIAL).color(theme.text));

    let gibibytes = memory.used_kib() as f32 / 1024.0 / 1024.0;
    let text = Text::new(format!("{gibibytes:.1}G"))
        .size(12.0)
        .font(fonts::BODY)
        .weight(Weight::Medium)
        .color(theme.text);

    Row::new(children![Stack::new(children![ring, icon]), text])
        .gap(5.0)
        .align(Center)
}

fn bluetooth(theme: &Theme) -> Rectangle {
    let bt = Bluetooth::read();
    let powered = bt.powered();
    let connected = bt.devices().iter().any(|d| d.connected());

    let (glyph, color) = if !powered {
        (BT_OFF, theme.muted_text)
    } else if connected {
        (BT_CONNECTED, theme.accent)
    } else {
        (BT_ON, theme.text)
    };

    icon_button(glyph, 15.0, color, |_| {
        Overlay::toggle_utility_page(Page::Bluetooth);
    })
}

fn wifi(theme: &Theme) -> Rectangle {
    let net = Network::read();

    let (glyph, color) = match net.link() {
        Link::Offline => (WIFI_OFF, theme.muted_text),
        Link::Wired => (WIFI_WIRED, theme.text),
        Link::Other => (WIFI_4, theme.accent),
        Link::Wifi => {
            let strength = net.strength();
            let icon = if strength > 75 {
                WIFI_4
            } else if strength > 50 {
                WIFI_3
            } else if strength > 25 {
                WIFI_2
            } else {
                WIFI_1
            };
            (icon, theme.text)
        }
    };

    icon_button(glyph, 15.0, color, |_| {
        Overlay::toggle_utility_page(Page::Wifi);
    })
}

fn icon_button(
    glyph: &str,
    size: f32,
    color: Color,
    on_click: impl Fn(Button) + 'static,
) -> Rectangle {
    Rectangle::new()
        .width(22.0)
        .height(24.0)
        .cursor(Pointer)
        .on_click(on_click)
        .align_child(Center, Center)
        .child(
            Text::new(glyph)
                .size(size)
                .font(fonts::NERD)
                .tight()
                .color(color),
        )
}

// matches lickintosh Clock.qml ("ddd d MMM  HH:mm") + red unread notification pill
fn clock_with_badge(theme: &Theme, show_seconds: bool, show_badge: bool) -> Rectangle {
    let clock = Clock::read();
    let label = format!("{}  {}", clock.short_date(), clock.time(show_seconds));
    let unread = Notifications::read().list().len();

    let mut row_items: Vec<Box<dyn Widget>> = vec![Box::new(
        Text::new(&label)
            .size(12.5)
            .font(fonts::BODY)
            .weight(Weight::SemiBold)
            .color(theme.text),
    )];

    let mut width = pill::text_width(&label, 12.5) + 12.0;

    if show_badge && unread > 0 {
        let badge_text = if unread > 99 {
            String::from("99+")
        } else {
            unread.to_string()
        };
        let badge_w = (pill::text_width(&badge_text, 10.0) + 10.0).max(16.0);
        width += 6.0 + badge_w;

        let badge = Rectangle::new()
            .width(badge_w)
            .height(16.0)
            .radius(Full)
            .fill(theme.danger)
            .align_child(Center, Center)
            .child(
                Text::new(badge_text)
                    .size(10.0)
                    .font(fonts::BODY)
                    .weight(Weight::Bold)
                    .tight()
                    .color(Color::WHITE),
            );

        row_items.push(Box::new(badge));
    }

    Rectangle::new()
        .width(width)
        .height(24.0)
        .cursor(Pointer)
        .on_click(|_| Overlay::toggle_utility_page(Page::Notifications))
        .align_child(Center, Center)
        .child(Row::new(row_items).gap(6.0).align(Center))
}

fn notif_button(theme: &Theme, show_badge: bool) -> Rectangle {
    let unread = Notifications::read().list().len();
    let mut parts: Vec<Box<dyn Widget>> = vec![Box::new(
        Text::new("󰂚")
            .size(15.0)
            .font(fonts::NERD)
            .tight()
            .color(theme.text),
    )];
    let mut width = 22.0;

    if show_badge && unread > 0 {
        let badge_text = if unread > 99 {
            String::from("99+")
        } else {
            unread.to_string()
        };
        let badge_w = (pill::text_width(&badge_text, 10.0) + 8.0).max(15.0);
        width += 4.0 + badge_w;
        parts.push(Box::new(
            Rectangle::new()
                .width(badge_w)
                .height(15.0)
                .radius(Full)
                .fill(theme.danger)
                .align_child(Center, Center)
                .child(
                    Text::new(badge_text)
                        .size(9.5)
                        .font(fonts::BODY)
                        .weight(Weight::Bold)
                        .tight()
                        .color(Color::WHITE),
                ),
        ));
    }

    Rectangle::new()
        .width(width)
        .height(24.0)
        .cursor(Pointer)
        .on_click(|_| Overlay::toggle_utility_page(Page::Notifications))
        .align_child(Center, Center)
        .child(Row::new(parts).gap(4.0).align(Center))
}

fn recording_pill(theme: &Theme) -> Option<Rectangle> {
    let status = recorder::status();

    RECORDING.with_borrow_mut(|shown| {
        let (width, text) =
            shown.get_or_insert_with(|| (motion::spatial(0.0, RECORDING_DURATION), String::new()));

        if let Some(time) = status.as_ref() {
            text.clone_from(time);
        }

        let full = 10.0 + 8.0 + 6.0 + pill::text_width(text, 12.0) + 10.0;
        width.to(if status.is_some() { full } else { 0.0 });

        let current = width.value();

        if current < 1.0 {
            return None;
        }

        let dot = Text::new(RECORDING_DOT)
            .size(8.0)
            .font(fonts::NERD)
            .color(Color::WHITE);

        let segment = pill::view(current, theme.danger)
            .clip()
            .cursor(Pointer)
            .on_click(|_| Overlay::toggle_utility_page(Page::Record))
            .padding(Padding {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 8.0,
            })
            .align_child(Center, Center)
            .child(
                Row::new(children![
                    dot,
                    Text::new(text.as_str())
                        .size(12.0)
                        .font(fonts::BODY)
                        .weight(Weight::Medium)
                        .color(Color::WHITE)
                ])
                .gap(6.0)
                .align(Center),
            );

        Some(segment)
    })
}

fn scroll_volume(scroll: Scroll) {
    let current = i32::from(Audio::read().volume());
    let change = if scroll.y < 0.0 { STEP } else { -STEP };
    Audio::set_volume((current + change).clamp(0, 100) as u8);
}
