use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use amane::{
    Apps, Button, Center, Color, End, Full, Image, InputArea, Layer, LayerWindow, Monitor,
    Padding, Parent, Pointer, Rectangle, Row, Service, Shadow, Stack, Text, Vertical, Weight,
    Widget, Zone, children,
};

use crate::app_icon;
use crate::fonts;
use crate::hypr::{self, HyprClient};
use crate::lock_screen::Curtain;
use crate::motion::{self, Glide};
use crate::settings::Settings;
use crate::theme::{self, Theme};

const DEFAULT_BOTTOM_MARGIN: f32 = 8.0;
const PILL_PADDING_X: f32 = 12.0;
const PILL_PADDING_Y: f32 = 8.0;
const ICON_GAP: f32 = 10.0;
const MAX_SCALE: f32 = 1.38;
const TRIGGER_HEIGHT: f32 = 8.0;
const MAG_DURATION: u64 = 160;
const SHOW_DURATION: u64 = 240;

#[derive(Clone)]
struct DockItem {
    id: String,
    label: String,
    launch_cmd: String,
    icon_path: Option<PathBuf>,
    fallback_glyph: &'static str,
    running_addresses: Vec<String>,
    focused: bool,
    pinned: bool,
}

pub struct Dock {
    pub clients: Vec<HyprClient>,
    pub hidden_override: bool,
}

thread_local! {
    static HOVERED_INDEX: Cell<Option<usize>> = const { Cell::new(None) };
    static BAR_HOVERED: Cell<bool> = const { Cell::new(false) };
    static SCALES: RefCell<HashMap<String, Glide>> = RefCell::new(HashMap::new());
}

impl Service for Dock {
    fn new() -> Self {
        Self {
            clients: hypr::clients(),
            hidden_override: false,
        }
    }

    fn listen() {
        let Some(socket_path) = hypr::socket2_path() else {
            return;
        };

        let Ok(stream) = UnixStream::connect(socket_path) else {
            return;
        };

        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else {
                break;
            };

            if line.starts_with("openwindow>>")
                || line.starts_with("closewindow>>")
                || line.starts_with("activewindow>>")
                || line.starts_with("activewindowv2>>")
                || line.starts_with("movewindow>>")
                || line.starts_with("workspace>>")
                || line.starts_with("focusedmon>>")
            {
                let next = hypr::clients();
                let changed = {
                    let state = Self::read();
                    state.clients != next
                };
                if changed {
                    Self::write().clients = next;
                }
            }
        }
    }
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let settings = Settings::read();
    let enabled = settings.flag("dock_enabled");
    let auto_hide = settings.flag("dock_auto_hide");
    let icon_size = settings.number("dock_size").clamp(32.0, 68.0);
    let pinned_raw = settings.text("dock_pinned").to_string();
    drop(settings);

    let dock = Dock::read();
    if !enabled || dock.hidden_override {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .align_vertical(Vertical::Bottom)
            .layer(Layer::Top)
            .space(Zone::Ignore)
            .namespace("amane-dock")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    }

    let items = build_items(&pinned_raw, &dock.clients);
    drop(dock);

    if items.is_empty() {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .align_vertical(Vertical::Bottom)
            .layer(Layer::Top)
            .space(Zone::Ignore)
            .namespace("amane-dock")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    }

    let theme = theme::current();
    let hovered = HOVERED_INDEX.get();
    let bar_hover = BAR_HOVERED.get();
    let should_show = !auto_hide || bar_hover || hovered.is_some();

    let shown = motion::follow(
        &format!("dock:show:{}", monitor.name),
        if should_show { 1.0 } else { 0.0 },
        SHOW_DURATION,
    );

    let pill_height = icon_size + PILL_PADDING_Y * 2.0;
    let count = items.len() as f32;
    let inner_width = count * icon_size + (count - 1.0).max(0.0) * ICON_GAP;
    let pill_width = inner_width + PILL_PADDING_X * 2.0;

    // extra vertical headroom for hover magnification + tooltip pill
    let win_height = pill_height + icon_size * (MAX_SCALE - 1.0) + 34.0 + DEFAULT_BOTTOM_MARGIN;
    let slide_y = (1.0 - shown) * (pill_height + DEFAULT_BOTTOM_MARGIN + 6.0);

    let mut row_widgets: Vec<Box<dyn Widget>> = Vec::new();
    let mut tooltip_label: Option<(usize, String)> = None;

    for (idx, item) in items.iter().enumerate() {
        let target_scale = match hovered {
            Some(h) if h == idx => MAX_SCALE,
            Some(h) if h.abs_diff(idx) == 1 => 1.0 + (MAX_SCALE - 1.0) * 0.45,
            _ => 1.0,
        };

        let scale = SCALES.with_borrow_mut(|map| {
            let glide = map
                .entry(item.id.clone())
                .or_insert_with(|| motion::spatial(1.0, MAG_DURATION));
            glide.to(target_scale);
            glide.value()
        });

        if hovered == Some(idx) {
            tooltip_label = Some((idx, item.label.clone()));
        }

        row_widgets.push(Box::new(dock_icon(item, idx, icon_size, scale, &theme)));
    }

    let glass_bg = if theme.light {
        theme::with_opacity(theme.background, 0.56)
    } else {
        theme::with_opacity(theme.background, 0.46)
    };
    let border_color = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 30)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 34)
    };

    let capsule = Rectangle::new()
        .width(pill_width)
        .height(pill_height)
        .radius(20.0)
        .fill(glass_bg)
        .border(1.0, border_color)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.32)
                .blur(18.0)
                .offset(0.0, 6.0),
        )
        .align_child(Center, End)
        .padding(Padding {
            top: PILL_PADDING_Y,
            right: PILL_PADDING_X,
            bottom: PILL_PADDING_Y,
            left: PILL_PADDING_X,
        })
        .on_hover(|inside| {
            BAR_HOVERED.set(inside);
            if !inside {
                HOVERED_INDEX.set(None);
            }
        })
        .child(Row::new(row_widgets).gap(ICON_GAP).align(End));

    let mut layers: Vec<Box<dyn Widget>> = Vec::new();

    if let Some((idx, label)) = tooltip_label
        && should_show
    {
        let label_w = crate::bar::pill::text_width(&label, 11.5) + 18.0;
        let center_x = (monitor.width as f32 - pill_width) / 2.0
            + PILL_PADDING_X
            + idx as f32 * (icon_size + ICON_GAP)
            + icon_size / 2.0;
        let tip_x = (center_x - label_w / 2.0).clamp(8.0, monitor.width as f32 - label_w - 8.0);
        let tip_y = win_height - DEFAULT_BOTTOM_MARGIN - pill_height - icon_size * (MAX_SCALE - 1.0) - 26.0;

        let tip = Rectangle::new()
            .width(label_w)
            .height(22.0)
            .radius(Full)
            .fill(if theme.light {
                theme::with_opacity(theme.surface, 0.92)
            } else {
                Color::rgba(0x1e, 0x1e, 0x2e, 232)
            })
            .border(1.0, border_color)
            .align_child(Center, Center)
            .child(
                Text::new(label)
                    .size(11.5)
                    .font(fonts::BODY)
                    .weight(Weight::Medium)
                    .color(theme.text),
            )
            .translate(tip_x, tip_y);

        layers.push(Box::new(tip));
    }

    let dock_x = (monitor.width as f32 - pill_width) / 2.0;
    let dock_y = win_height - DEFAULT_BOTTOM_MARGIN - pill_height + slide_y;

    let trigger_top = if should_show {
        (dock_y - icon_size * (MAX_SCALE - 1.0)).max(0.0)
    } else {
        (win_height - TRIGGER_HEIGHT).max(0.0)
    };
    let trigger_h = (win_height - trigger_top).max(TRIGGER_HEIGHT);

    // Invisible bottom-edge hover zone so moving the pointer to the bottom edge
    // always wakes an auto-hidden dock (even while the capsule is slid off-screen).
    if auto_hide {
        let trigger = Rectangle::new()
            .width(pill_width + 48.0)
            .height(trigger_h)
            .fill(Color::TRANSPARENT)
            .on_hover(|inside| {
                BAR_HOVERED.set(inside);
                if !inside {
                    HOVERED_INDEX.set(None);
                }
            })
            .translate((dock_x - 24.0).max(0.0), trigger_top);
        layers.push(Box::new(trigger));
    }

    layers.push(Box::new(capsule.translate(dock_x, dock_y)));

    // Only the dock pill (or the thin auto-hide trigger strip) receives clicks
    let input = if should_show {
        let hit_top = (dock_y - icon_size * (MAX_SCALE - 1.0)).max(0.0);
        vec![InputArea {
            x: (dock_x - 24.0).max(0.0) as i32,
            y: hit_top as i32,
            width: (pill_width + 48.0).ceil() as i32,
            height: (win_height - hit_top).ceil() as i32,
        }]
    } else {
        vec![InputArea {
            x: (dock_x - 24.0).max(0.0) as i32,
            y: (win_height - TRIGGER_HEIGHT).max(0.0) as i32,
            width: (pill_width + 48.0).ceil() as i32,
            height: TRIGGER_HEIGHT as i32,
        }]
    };

    // Reserve space only when dock stays permanently visible
    let space = if auto_hide {
        Zone::Ignore
    } else {
        Zone::Reserve
    };

    LayerWindow::new()
        .width(Full)
        .height(win_height)
        .align_vertical(Vertical::Bottom)
        .layer(Layer::Top)
        .space(space)
        .reserve(if auto_hide {
            0.0
        } else {
            pill_height + DEFAULT_BOTTOM_MARGIN
        })
        .namespace("amane-dock")
        .input_region(input)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .opacity(Curtain::read().items.value())
                .child(Stack::new(layers).width(Parent).height(Parent)),
        )
}

fn dock_icon(item: &DockItem, index: usize, base_size: f32, scale: f32, theme: &Theme) -> Rectangle {
    let size = base_size * scale;
    let running = !item.running_addresses.is_empty();
    let focused = item.focused;

    let icon_visual: Rectangle = if let Some(path) = &item.icon_path {
        Rectangle::new()
            .width(size - 6.0)
            .height(size - 6.0)
            .radius(12.0 * scale)
            .clip()
            .fill(Image::contain(path).thumbnail(128, 128))
    } else {
        Rectangle::new()
            .width(size - 6.0)
            .height(size - 6.0)
            .radius(12.0 * scale)
            .fill(theme::with_opacity(theme.accent, 0.22))
            .align_child(Center, Center)
            .child(
                Text::new(item.fallback_glyph)
                    .size(size * 0.48)
                    .font(fonts::NERD)
                    .tight()
                    .color(theme.text),
            )
    };

    let dot = Rectangle::new()
        .width(if focused { 10.0 } else { 4.0 })
        .height(4.0)
        .radius(Full)
        .fill(if focused {
            theme.accent
        } else if running {
            theme.secondary_text
        } else {
            Color::TRANSPARENT
        });

    let addresses = item.running_addresses.clone();
    let launch_cmd = item.launch_cmd.clone();

    let slot = Rectangle::new()
        .width(base_size)
        .height(size + 8.0)
        .cursor(Pointer)
        .on_hover(move |inside| {
            if inside {
                HOVERED_INDEX.set(Some(index));
            } else if HOVERED_INDEX.get() == Some(index) {
                HOVERED_INDEX.set(None);
            }
        })
        .on_click(move |button| match button {
            Button::Right => {
                if let Some(addr) = addresses.first() {
                    hypr::close_window(addr);
                } else if !launch_cmd.is_empty() {
                    amane::spawn(&launch_cmd);
                }
            }
            Button::Middle => {
                if !launch_cmd.is_empty() {
                    amane::spawn(&launch_cmd);
                }
            }
            Button::Left => {
                if let Some(addr) = addresses.first() {
                    hypr::focus_window(addr);
                } else if !launch_cmd.is_empty() {
                    amane::spawn(&launch_cmd);
                }
            }
        })
        .align_child(Center, End);

    let stack = amane::Column::new(children![
        Rectangle::new()
            .width(size)
            .height(size)
            .align_child(Center, Center)
            .child(icon_visual),
        dot,
    ])
    .gap(3.0)
    .align(Center);

    slot.child(stack)
}

fn build_items(pinned_raw: &str, clients: &[HyprClient]) -> Vec<DockItem> {
    let apps = Apps::read();
    let app_list = apps.list();

    let find_app = |needle: &str| {
        let low = needle.to_lowercase();
        let short = low.rsplit('.').next().unwrap_or(&low);

        app_list.iter().find(|a| {
            let name = a.name().to_lowercase();
            let exec = a.exec().to_lowercase();
            name == low || name == short || exec.contains(short) || name.contains(short)
        })
    };

    let mut items: Vec<DockItem> = Vec::new();
    let mut matched_clients: Vec<bool> = vec![false; clients.len()];

    for raw in pinned_raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let low = raw.to_lowercase();
        let mut addrs = Vec::new();
        let mut focused = false;

        for (i, c) in clients.iter().enumerate() {
            let cls = c.class.to_lowercase();
            let short = cls.rsplit('.').next().unwrap_or(&cls);
            if cls == low || short == low || cls.contains(&low) || low.contains(short) {
                matched_clients[i] = true;
                addrs.push(c.address.clone());
                if c.focus_history_id == 0 {
                    focused = true;
                }
            }
        }

        let app = find_app(raw);
        let label = app
            .map(|a| a.name().to_string())
            .unwrap_or_else(|| capitalize(raw));
        let launch_cmd = app
            .map(|a| a.exec().to_string())
            .unwrap_or_else(|| raw.to_string());
        let icon_path = app
            .and_then(|a| app_icon::path(a))
            .map(|p| p.to_path_buf());

        items.push(DockItem {
            id: format!("pin:{low}"),
            label,
            launch_cmd,
            icon_path,
            fallback_glyph: glyph_for(&low),
            running_addresses: addrs,
            focused,
            pinned: true,
        });
    }

    // append any unpinned running apps grouped by class
    for (i, c) in clients.iter().enumerate() {
        if matched_clients[i] {
            continue;
        }
        let low = c.class.to_lowercase();
        let key = format!("run:{low}");
        if let Some(existing) = items.iter_mut().find(|it| !it.pinned && it.id == key) {
            existing.running_addresses.push(c.address.clone());
            if c.focus_history_id == 0 {
                existing.focused = true;
            }
            continue;
        }

        let app = find_app(&c.class);
        let short = c.class.rsplit('.').next().unwrap_or(&c.class);
        let label = app
            .map(|a| a.name().to_string())
            .unwrap_or_else(|| capitalize(short));
        let launch_cmd = app
            .map(|a| a.exec().to_string())
            .unwrap_or_else(|| short.to_string());
        let icon_path = app
            .and_then(|a| app_icon::path(a))
            .map(|p| p.to_path_buf());

        items.push(DockItem {
            id: key,
            label,
            launch_cmd,
            icon_path,
            fallback_glyph: glyph_for(&low),
            running_addresses: vec![c.address.clone()],
            focused: c.focus_history_id == 0,
            pinned: false,
        });
    }

    items
}

fn glyph_for(class: &str) -> &'static str {
    if class.contains("ghostty") || class.contains("kitty") || class.contains("term") {
        "󰆍"
    } else if class.contains("chrome") || class.contains("firefox") || class.contains("zen") {
        "󰖟"
    } else if class.contains("maia") || class.contains("strata") || class.contains("thunar") {
        "󰉋"
    } else if class.contains("spotify") || class.contains("music") {
        "󰓇"
    } else if class.contains("zed") || class.contains("code") || class.contains("nvim") {
        "󰨞"
    } else if class.contains("obsidian") {
        "󰠮"
    } else {
        "󰣆"
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.extend(first.to_uppercase());
    out.push_str(chars.as_str());
    out
}

pub fn ipc(arguments: &[String]) -> String {
    let cmd = arguments.first().map(String::as_str).unwrap_or("toggle");
    let mut dock = Dock::write();
    match cmd {
        "show" => dock.hidden_override = false,
        "hide" => dock.hidden_override = true,
        _ => dock.hidden_override = !dock.hidden_override,
    }
    String::from("ok")
}
