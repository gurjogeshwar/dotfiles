use std::cell::RefCell;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use amane::{
    Center, Color, Column, Full, InputArea, Layer, LayerWindow, Monitor, Parent, Pointer,
    Rectangle, Service, Stack, Text, Weight, Widget, Zone, children,
};

use crate::bar;
use crate::fonts;
use crate::lock_screen::Curtain;
use crate::settings::Settings;
use crate::theme::{self, Theme};

const TILE_W: f32 = 96.0;
const TILE_H: f32 = 92.0;
const GAP: f32 = 12.0;
const MARGIN_X: f32 = 24.0;
const MARGIN_TOP: f32 = 24.0;

#[derive(Clone, PartialEq)]
struct DesktopItem {
    name: String,
    path: String,
    is_dir: bool,
}

pub struct DesktopIcons {
    items: Vec<DesktopItem>,
    selected: Option<String>,
}

thread_local! {
    static LAST_CLICK: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) };
}

impl Service for DesktopIcons {
    fn new() -> Self {
        Self {
            items: scan_desktop(),
            selected: None,
        }
    }

    fn listen() {
        let Some(home) = env::var("HOME").ok() else {
            return;
        };
        let dir = format!("{home}/Desktop");
        let changes = amane::watch_file(&dir);
        for _ in changes {
            let next = scan_desktop();
            let changed = Self::read().items != next;
            if changed {
                Self::write().items = next;
            }
        }
    }
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    if !Settings::read().flag("desktop_icons_enabled") {
        return hidden();
    }

    let state = DesktopIcons::read();
    if state.items.is_empty() {
        return hidden();
    }

    let items = state.items.clone();
    let selected = state.selected.clone();
    drop(state);

    let theme = theme::current();
    let height = (monitor.height as f32 - bar::reserved()).max(200.0);
    let rows = ((height - MARGIN_TOP * 2.0) / (TILE_H + GAP)).floor().max(1.0) as usize;

    let mut children_vec: Vec<Box<dyn Widget>> = Vec::new();
    let mut input_areas: Vec<InputArea> = Vec::new();

    for (idx, item) in items.iter().enumerate() {
        let col = idx / rows;
        let row = idx % rows;
        let x = monitor.width as f32 - MARGIN_X - TILE_W - col as f32 * (TILE_W + GAP);
        let y = MARGIN_TOP + row as f32 * (TILE_H + GAP);
        if x < 0.0 {
            break;
        }

        let is_selected = selected.as_deref() == Some(item.path.as_str());
        children_vec.push(Box::new(tile(item, is_selected, &theme).translate(x, y)));
        input_areas.push(InputArea {
            x: x as i32,
            y: y as i32,
            width: TILE_W as i32,
            height: TILE_H as i32,
        });
    }

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Bottom)
        .space(Zone::Respect)
        .namespace("amane-desktop-icons")
        .input_region(input_areas)
        .visible(true)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .opacity(Curtain::read().items.value())
                .child(Stack::new(children_vec).width(Parent).height(Parent)),
        )
}

fn tile(item: &DesktopItem, selected: bool, theme: &Theme) -> Rectangle {
    let (glyph, color) = icon_for(item, theme);

    let badge = Rectangle::new()
        .width(48.0)
        .height(48.0)
        .radius(12.0)
        .fill(theme::with_opacity(color, 0.22))
        .align_child(Center, Center)
        .child(Text::new(glyph).size(26.0).font(fonts::NERD).tight().color(color));

    let label = Rectangle::new()
        .width(TILE_W - 8.0)
        .height(28.0)
        .align_child(Center, Center)
        .child(
            Text::new(&item.name)
                .size(11.0)
                .font(fonts::BODY)
                .weight(Weight::Medium)
                .color(Color::WHITE)
                .elide(),
        );

    let path = item.path.clone();

    Rectangle::new()
        .width(TILE_W)
        .height(TILE_H)
        .radius(12.0)
        .fill(if selected {
            theme::with_opacity(theme.accent, 0.28)
        } else {
            Color::TRANSPARENT
        })
        .border(
            if selected { 1.0 } else { 0.0 },
            if selected {
                theme.accent
            } else {
                Color::TRANSPARENT
            },
        )
        .cursor(Pointer)
        .on_click(move |_| handle_click(&path))
        .align_child(Center, Center)
        .child(Column::new(children![badge, label]).gap(4.0).align(Center))
}

fn handle_click(path: &str) {
    let is_double = LAST_CLICK.with_borrow_mut(|slot| {
        let now = Instant::now();
        let double = slot
            .as_ref()
            .is_some_and(|(prev, t)| prev == path && now.duration_since(*t) < Duration::from_millis(450));
        *slot = Some((path.to_string(), now));
        double
    });

    DesktopIcons::write().selected = Some(path.to_string());

    if is_double {
        let escaped = path.replace('\'', "'\\''");
        amane::spawn(&format!("xdg-open '{escaped}'"));
    }
}

fn icon_for(item: &DesktopItem, theme: &Theme) -> (&'static str, Color) {
    if item.is_dir {
        return ("󰉋", theme.accent);
    }
    let low = item.name.to_lowercase();
    if low.ends_with(".png") || low.ends_with(".jpg") || low.ends_with(".jpeg") || low.ends_with(".webp") {
        ("󰸉", theme.success)
    } else if low.ends_with(".mp4") || low.ends_with(".mkv") || low.ends_with(".webm") {
        ("󰕧", theme.danger)
    } else if low.ends_with(".pdf") {
        ("󰈦", theme.danger)
    } else if low.ends_with(".zip") || low.ends_with(".tar.gz") || low.ends_with(".tar") {
        ("󰗄", theme.accent)
    } else {
        ("󰈙", theme.text)
    }
}

fn scan_desktop() -> Vec<DesktopItem> {
    let Ok(home) = env::var("HOME") else {
        return Vec::new();
    };
    let dir = PathBuf::from(format!("{home}/Desktop"));
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut items = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        items.push(DesktopItem {
            name,
            is_dir: path.is_dir(),
            path: path.display().to_string(),
        });
    }
    items.sort_by_key(|it| (!it.is_dir, it.name.to_lowercase()));
    items
}

fn hidden() -> LayerWindow {
    LayerWindow::new()
        .width(1.0)
        .height(1.0)
        .layer(Layer::Bottom)
        .space(Zone::Respect)
        .namespace("amane-desktop-icons")
        .click_through()
        .visible(false)
        .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT))
}
