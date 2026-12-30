use std::thread;

use amane::{
    Center, Color, Column, Full, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Monitor,
    Padding, Parent, Pointer, Rectangle, Row, Service, Shadow, Stack, Start, Text, Vertical,
    Weight, Widget, Zone, children,
};

use crate::bar::{self, pill};
use crate::fonts;
use crate::theme;
use crate::tray::{self, MenuEntry};

const MIN_WIDTH: f32 = 188.0;
const MAX_WIDTH: f32 = 280.0;
const ROW_HEIGHT: f32 = 28.0;
const SEP_HEIGHT: f32 = 9.0;
const PAD_X: f32 = 6.0;
const PAD_Y: f32 = 6.0;
const DEFAULT_RIGHT_MARGIN: i32 = 210;

pub struct TrayMenu {
    pub open: bool,
    pub service: String,
    pub menu_path: String,
    pub title: String,
    pub entries: Vec<MenuEntry>,
    pub hovered: Option<i32>,
    pub loading: bool,
    pub right_margin: i32,
    generation: u64,
}

impl Service for TrayMenu {
    fn new() -> Self {
        Self {
            open: false,
            service: String::new(),
            menu_path: String::new(),
            title: String::new(),
            entries: Vec::new(),
            hovered: None,
            loading: false,
            right_margin: DEFAULT_RIGHT_MARGIN,
            generation: 0,
        }
    }

    fn listen() {}
}

pub fn toggle(service: String, menu_path: String, title: String, right_margin: i32) {
    let should_close = {
        let state = TrayMenu::read();
        state.open && state.service == service
    };

    if should_close {
        close();
        return;
    }

    let generation = {
        let mut state = TrayMenu::write();
        state.generation = state.generation.wrapping_add(1);
        state.open = true;
        state.service = service.clone();
        state.menu_path = menu_path.clone();
        state.title = title;
        state.entries.clear();
        state.hovered = None;
        state.loading = true;
        state.right_margin = right_margin.max(12);
        state.generation
    };

    thread::spawn(move || {
        let entries = tray::fetch_menu(&service, &menu_path);
        let mut state = TrayMenu::write();
        if state.open && state.generation == generation {
            state.entries = entries;
            state.loading = false;
        }
    });
}

pub fn close() {
    let mut state = TrayMenu::write();
    if !state.open {
        return;
    }
    state.open = false;
    state.hovered = None;
    state.loading = false;
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let state = TrayMenu::read();

    if !state.open {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .layer(Layer::Overlay)
            .space(Zone::Ignore)
            .namespace("amane-tray-menu")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    }

    let theme = theme::current();
    let service = state.service.clone();
    let menu_path = state.menu_path.clone();
    let entries = state.entries.clone();
    let hovered = state.hovered;
    let loading = state.loading;
    let title = state.title.clone();
    let right_margin = state.right_margin;
    drop(state);

    let mut content_width = MIN_WIDTH;
    for entry in &entries {
        if let MenuEntry::Item { label, has_submenu, .. } = entry {
            let extra = if *has_submenu { 18.0 } else { 0.0 };
            let w = pill::text_width(label, 12.5) + 28.0 + extra;
            content_width = content_width.max(w);
        }
    }
    let menu_width = content_width.min(MAX_WIDTH);

    let bg = if theme.light {
        theme::with_opacity(Color::rgb(0xf6, 0xf6, 0xf8), 0.94)
    } else {
        theme::with_opacity(Color::rgb(0x1e, 0x1e, 0x22), 0.94)
    };
    let border = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 32)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 34)
    };
    let sep_color = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 22)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 24)
    };
    let hover_bg = if theme.light {
        theme.accent
    } else {
        theme::with_opacity(theme.accent, 0.85)
    };

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();
    let mut total_height = PAD_Y * 2.0;

    if loading && entries.is_empty() {
        rows.push(Box::new(status_row(&title, "Loading…", menu_width - PAD_X * 2.0, theme.muted_text)));
        total_height += ROW_HEIGHT;
    } else if entries.is_empty() {
        rows.push(Box::new(status_row(&title, "No menu items", menu_width - PAD_X * 2.0, theme.muted_text)));
        total_height += ROW_HEIGHT;
    } else {
        let row_w = menu_width - PAD_X * 2.0;
        for entry in entries {
            match entry {
                MenuEntry::Separator => {
                    total_height += SEP_HEIGHT;
                    rows.push(Box::new(
                        Rectangle::new()
                            .width(row_w)
                            .height(SEP_HEIGHT)
                            .padding(Padding {
                                top: 4.0,
                                right: 8.0,
                                bottom: 4.0,
                                left: 8.0,
                            })
                            .child(Rectangle::new().width(Parent).height(1.0).fill(sep_color)),
                    ));
                }
                MenuEntry::Item {
                    id,
                    label,
                    enabled,
                    has_submenu,
                } => {
                    total_height += ROW_HEIGHT;
                    let is_hovered = enabled && hovered == Some(id);
                    let fg = if !enabled {
                        theme.muted_text
                    } else if is_hovered {
                        Color::WHITE
                    } else {
                        theme.text
                    };

                    let mut inner: Vec<Box<dyn Widget>> = vec![Box::new(
                        Text::new(label)
                            .size(12.5)
                            .font(fonts::BODY)
                            .weight(Weight::Medium)
                            .color(fg),
                    )];

                    if has_submenu {
                        inner.push(Box::new(
                            Text::new("›")
                                .size(13.0)
                                .font(fonts::BODY)
                                .color(if is_hovered { Color::WHITE } else { theme.muted_text }),
                        ));
                    }

                    let svc = service.clone();
                    let mp = menu_path.clone();
                    let mut row = Rectangle::new()
                        .width(row_w)
                        .height(ROW_HEIGHT)
                        .radius(6.0)
                        .fill(if is_hovered { hover_bg } else { Color::TRANSPARENT })
                        .padding(Padding {
                            top: 0.0,
                            right: 10.0,
                            bottom: 0.0,
                            left: 10.0,
                        })
                        .align_child(Start, Center)
                        .child(
                            Row::new(inner)
                                .width(Parent)
                                .justify(amane::SpaceBetween)
                                .align(Center),
                        );

                    if enabled {
                        row = row
                            .cursor(Pointer)
                            .on_hover(move |inside| {
                                let mut state = TrayMenu::write();
                                if inside {
                                    state.hovered = Some(id);
                                } else if state.hovered == Some(id) {
                                    state.hovered = None;
                                }
                            })
                            .on_click(move |_| {
                                close();
                                tray::trigger_menu_item(svc.clone(), mp.clone(), id);
                            });
                    }

                    rows.push(Box::new(row));
                }
            }
        }
    }

    let top_offset = bar::height() + 4.0;
    let clamped_right = (right_margin as f32)
        .min((monitor.width as f32 - menu_width - 10.0).max(10.0))
        .max(10.0);
    let left_offset = (monitor.width as f32 - clamped_right - menu_width).max(10.0);

    let card = Rectangle::new()
        .width(menu_width)
        .height(total_height)
        .radius(10.0)
        .fill(bg)
        .border(1.0, border)
        .shadow(
            Shadow::drop(Color::rgba(0, 0, 0, 120))
                .blur(24.0)
                .offset(0.0, 8.0),
        )
        .padding(Padding {
            top: PAD_Y,
            right: PAD_X,
            bottom: PAD_Y,
            left: PAD_X,
        })
        .translate(left_offset, top_offset)
        .child(Column::new(rows));

    let backdrop = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Color::TRANSPARENT)
        .on_click(|_| close());

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Left)
        .margin(Margin::default())
        .layer(Layer::Overlay)
        .space(Zone::Ignore)
        .namespace("amane-tray-menu")
        .keyboard(Keyboard::OnDemand)
        .on_key(|key| {
            if key == Key::Escape {
                close();
            }
        })
        .child(Stack::new(children![backdrop, card]))
}

fn status_row(_title: &str, text: &str, width: f32, color: Color) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(ROW_HEIGHT)
        .padding(Padding {
            top: 0.0,
            right: 10.0,
            bottom: 0.0,
            left: 10.0,
        })
        .align_child(Start, Center)
        .child(
            Text::new(text)
                .size(12.0)
                .font(fonts::BODY)
                .color(color),
        )
}
