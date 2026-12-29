use std::path::PathBuf;

use amane::{
    Apps, Center, Color, Column, Full, Image, Key, Keyboard, Layer, LayerWindow, Monitor, Padding,
    Parent, Pointer, Rectangle, Row, Service, Shadow, Text, Vertical, Weight, Widget, Zone,
    children,
};

use crate::app_icon;
use crate::fonts;
use crate::hypr::{self, HyprClient};
use crate::theme::{self, Theme};

const CARD_WIDTH: f32 = 112.0;
const CARD_HEIGHT: f32 = 126.0;
const CARD_GAP: f32 = 12.0;
const MAX_VISIBLE: usize = 8;

pub struct Switcher {
    pub shown: bool,
    pub clients: Vec<HyprClient>,
    pub selected: usize,
}

impl Service for Switcher {
    fn new() -> Self {
        Self {
            shown: false,
            clients: Vec::new(),
            selected: 0,
        }
    }

    fn listen() {}
}

pub fn view(_monitor: &Monitor) -> LayerWindow {
    let switcher = Switcher::read();
    if !switcher.shown || switcher.clients.is_empty() {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .align_vertical(Vertical::Middle)
            .layer(Layer::Overlay)
            .space(Zone::Ignore)
            .keyboard(Keyboard::None)
            .namespace("amane-switcher")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    }

    let theme = theme::current();
    let clients = switcher.clients.clone();
    let selected = switcher.selected.min(clients.len().saturating_sub(1));
    drop(switcher);

    let apps = Apps::read();
    let app_list = apps.list();

    let count = clients.len().min(MAX_VISIBLE);
    let start = if selected >= count {
        selected + 1 - count
    } else {
        0
    };

    let mut cards: Vec<Box<dyn Widget>> = Vec::new();
    for (idx, client) in clients.iter().enumerate().skip(start).take(count) {
        let icon_path = find_icon(&client.class, app_list);
        cards.push(Box::new(card(client, idx, idx == selected, icon_path, &theme)));
    }

    let border_color = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 32)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 34)
    };

    let panel_bg = if theme.light {
        theme::with_opacity(theme.background, 0.78)
    } else {
        Color::rgba(0x18, 0x18, 0x25, 220)
    };

    let panel = Rectangle::new()
        .width(count as f32 * CARD_WIDTH + (count.saturating_sub(1)) as f32 * CARD_GAP + 36.0)
        .height(CARD_HEIGHT + 36.0)
        .radius(24.0)
        .fill(panel_bg)
        .border(1.0, border_color)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.42)
                .blur(28.0)
                .offset(0.0, 10.0),
        )
        .padding(Padding {
            top: 18.0,
            right: 18.0,
            bottom: 18.0,
            left: 18.0,
        })
        .align_child(Center, Center)
        .child(Row::new(cards).gap(CARD_GAP).align(Center));

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .align_vertical(Vertical::Middle)
        .layer(Layer::Overlay)
        .space(Zone::Ignore)
        .keyboard(Keyboard::Exclusive)
        .namespace("amane-switcher")
        .visible(true)
        .on_key(key_pressed)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(Color::rgba(0, 0, 0, 60))
                .on_click(|_| cancel())
                .align_child(Center, Center)
                .child(panel),
        )
}

fn card(
    client: &HyprClient,
    index: usize,
    selected: bool,
    icon_path: Option<PathBuf>,
    theme: &Theme,
) -> Rectangle {
    let icon_box = if let Some(path) = icon_path {
        Rectangle::new()
            .width(58.0)
            .height(58.0)
            .radius(14.0)
            .clip()
            .fill(Image::contain(path).thumbnail(128, 128))
    } else {
        Rectangle::new()
            .width(58.0)
            .height(58.0)
            .radius(14.0)
            .fill(theme::with_opacity(theme.accent, 0.25))
            .align_child(Center, Center)
            .child(
                Text::new("󰣆")
                    .size(28.0)
                    .font(fonts::NERD)
                    .tight()
                    .color(theme.text),
            )
    };

    let raw_label = if !client.class.is_empty() {
        client
            .class
            .rsplit('.')
            .next()
            .unwrap_or(&client.class)
            .to_string()
    } else {
        client.title.clone()
    };

    let label = Rectangle::new()
        .width(CARD_WIDTH - 14.0)
        .height(18.0)
        .align_child(Center, Center)
        .child(
            Text::new(raw_label)
                .size(12.0)
                .font(fonts::BODY)
                .weight(if selected {
                    Weight::SemiBold
                } else {
                    Weight::Medium
                })
                .color(theme.text)
                .elide(),
        );

    let ws_label = if client.is_special {
        client
            .workspace_name
            .strip_prefix("special:")
            .unwrap_or("special")
            .to_uppercase()
    } else {
        format!("WS {}", client.workspace_id)
    };
    let ws = Text::new(ws_label)
        .size(10.0)
        .font(fonts::BODY)
        .color(if selected {
            theme.accent
        } else {
            theme.muted_text
        });

    let address = client.address.clone();

    Rectangle::new()
        .width(CARD_WIDTH)
        .height(CARD_HEIGHT)
        .radius(16.0)
        .fill(if selected {
            theme::with_opacity(theme.accent, 0.22)
        } else {
            Color::TRANSPARENT
        })
        .border(
            if selected { 1.5 } else { 0.0 },
            if selected {
                theme.accent
            } else {
                Color::TRANSPARENT
            },
        )
        .cursor(Pointer)
        .on_click(move |_| {
            Switcher::write().shown = false;
            hypr::focus_window(&address);
        })
        .on_hover(move |inside| {
            if inside {
                Switcher::write().selected = index;
            }
        })
        .align_child(Center, Center)
        .child(Column::new(children![icon_box, label, ws]).gap(6.0).align(Center))
}

fn find_icon(class: &str, apps: &[amane::DesktopApp]) -> Option<PathBuf> {
    let low = class.to_lowercase();
    let short = low.rsplit('.').next().unwrap_or(&low);
    apps.iter()
        .find(|a| {
            let name = a.name().to_lowercase();
            let exec = a.exec().to_lowercase();
            name == low || name == short || exec.contains(short) || name.contains(short)
        })
        .and_then(|a| app_icon::path(a))
        .map(|p| p.to_path_buf())
}

fn key_pressed(key: Key) {
    match key {
        Key::Right | Key::Tab => step(1),
        Key::Left => step(-1),
        Key::Enter | Key::Space => confirm(),
        Key::Escape => cancel(),
        _ => {}
    }
}

fn step(delta: i64) {
    let mut s = Switcher::write();
    if !s.shown {
        let clients = hypr::clients();
        if clients.is_empty() {
            return;
        }
        let len = clients.len();
        s.clients = clients;
        s.selected = if len > 1 {
            if delta >= 0 { 1 } else { len - 1 }
        } else {
            0
        };
        s.shown = true;
        return;
    }

    let len = s.clients.len() as i64;
    if len == 0 {
        s.shown = false;
        return;
    }
    s.selected = (s.selected as i64 + delta).rem_euclid(len) as usize;
}

fn confirm() {
    let addr = {
        let mut s = Switcher::write();
        if !s.shown {
            return;
        }
        s.shown = false;
        s.clients.get(s.selected).map(|c| c.address.clone())
    };
    if let Some(addr) = addr {
        hypr::focus_window(&addr);
    }
}

fn cancel() {
    Switcher::write().shown = false;
}

pub fn ipc(arguments: &[String]) -> String {
    let cmd = arguments.first().map(String::as_str).unwrap_or("next");
    match cmd {
        "next" => step(1),
        "prev" => step(-1),
        "confirm" => confirm(),
        "cancel" | "hide" => cancel(),
        "toggle" => {
            if Switcher::read().shown {
                confirm();
            } else {
                step(1);
            }
        }
        _ => step(1),
    }
    String::from("ok")
}
