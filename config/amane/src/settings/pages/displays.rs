use std::env;
use std::fs;

use amane::{Center, Column, Pointer, Rectangle, Row, Text, Weight, Widget, children};

use super::super::button::{self, Style};
use super::super::page::Page;
use crate::fonts;
use crate::hypr::{self, HyprMonitor};
use crate::theme::Theme;

pub fn build(page: &mut Page) {
    let monitors = hypr::monitors();

    if monitors.is_empty() {
        page.card(
            64.0,
            Rectangle::new()
                .width(page.width)
                .height(64.0)
                .radius(14.0)
                .fill(page.theme.surface)
                .align_child(Center, Center)
                .child(
                    Text::new("No Hyprland monitors detected")
                        .size(13.0)
                        .font(fonts::BODY)
                        .color(page.theme.muted_text),
                ),
        );
        return;
    }

    for mon in &monitors {
        let card = monitor_card(page.theme, page.width, mon);
        page.card(74.0, card);
    }

    let save_note = Text::new("Scale changes apply live via hyprctl; click Save to write ~/.config/hypr/monitors.lua.")
        .size(11.0)
        .font(fonts::BODY)
        .color(page.theme.muted_text);

    let save_btn = button::view(page.theme, "Save monitors.lua", Style::Primary, true, move || {
        save_monitors_lua();
    });

    page.card(
        44.0,
        Row::new(children![save_note, save_btn])
            .width(page.width)
            .justify(amane::SpaceBetween)
            .align(Center),
    );
}

fn monitor_card(theme: &Theme, width: f32, mon: &HyprMonitor) -> Rectangle {
    let title = format!("{}  ({}×{} @ {:.0} Hz)", mon.name, mon.width, mon.height, mon.refresh);
    let subtitle = format!("{}  •  scale {:.2}  •  pos {}×{}", mon.description, mon.scale, mon.x, mon.y);

    let mut scale_buttons: Vec<Box<dyn Widget>> = Vec::new();
    for s in [1.0_f32, 1.25, 1.5, 2.0] {
        let active = (mon.scale - s).abs() < 0.05;
        let name = mon.name.clone();
        let mode = format!("{}x{}@{:.2}", mon.width, mon.height, mon.refresh);
        let pos = format!("{}x{}", mon.x, mon.y);

        let pill = Rectangle::new()
            .width(54.0)
            .height(28.0)
            .radius(8.0)
            .fill(if active {
                theme.accent
            } else {
                theme.selected_surface
            })
            .cursor(Pointer)
            .on_click(move |_| {
                hypr::set_monitor(&name, &mode, &pos, s);
            })
            .align_child(Center, Center)
            .child(
                Text::new(format!("{s:.2}x"))
                    .size(11.5)
                    .font(fonts::BODY)
                    .weight(Weight::Medium)
                    .color(if active { theme.on_accent } else { theme.text }),
            );
        scale_buttons.push(Box::new(pill));
    }

    let left = Column::new(children![
        Text::new(title)
            .size(13.5)
            .font(fonts::BODY)
            .weight(Weight::SemiBold)
            .color(theme.text),
        Text::new(subtitle)
            .size(11.0)
            .font(fonts::BODY)
            .color(theme.muted_text)
            .elide(),
    ])
    .gap(3.0);

    let right = Row::new(scale_buttons).gap(6.0).align(Center);

    Rectangle::new()
        .width(width)
        .height(74.0)
        .radius(14.0)
        .fill(theme.surface)
        .padding(amane::Padding {
            top: 12.0,
            right: 16.0,
            bottom: 12.0,
            left: 16.0,
        })
        .align_child(amane::Start, Center)
        .child(
            Row::new(children![left, right])
                .width(width - 32.0)
                .justify(amane::SpaceBetween)
                .align(Center),
        )
}

fn save_monitors_lua() {
    let monitors = hypr::monitors();
    if monitors.is_empty() {
        return;
    }

    let mut lua = String::from("-- Managed by amane Settings -> Displays\n");
    for m in monitors {
        lua.push_str(&format!(
            "hl.monitor({{\n  output = \"{}\",\n  mode = \"{}x{}@{:.2}\",\n  position = \"{}x{}\",\n  scale = \"{:.2}\",\n}})\n\n",
            m.name, m.width, m.height, m.refresh, m.x, m.y, m.scale
        ));
    }
    lua.push_str("hl.monitor({\n  output = \"\",\n  mode = \"preferred\",\n  position = \"auto\",\n  scale = \"1\",\n})\n");

    if let Ok(home) = env::var("HOME") {
        let _ = fs::write(format!("{home}/.config/hypr/monitors.lua"), lua);
    }
}
