pub mod art;
mod calendar_drawer;
mod cava;
#[allow(dead_code)]
mod fader;
pub mod hardware;
#[allow(dead_code)]
mod media;
mod media_card;
mod player;
mod quick_actions;
mod satellites;
mod sliders;
mod visualizer;
pub mod wave;

use std::cell::Cell;

use amane::{
    Button, Center, Color, Column, End, Full, Horizontal, InputArea, Key, Keyboard, Layer,
    LayerWindow, Margin, Monitor, Padding, Parent, Pointer, Rectangle, Row, Service, Shadow,
    Stack, Text, Vertical, Widget, Zone, children,
};

use super::Overlay;
use crate::fonts;
use crate::lock_screen::Curtain;

const MAX_PANEL_WIDTH: f32 = 560.0;
const HEADER_HEIGHT: f32 = 36.0;
const PAD_X: f32 = 22.0;
const PAD_TOP: f32 = 6.0;
const PAD_BOTTOM: f32 = 18.0;
const SECTION_GAP: f32 = 16.0;
const PANEL_RADIUS: f32 = 28.0;

// translucent dark frosted glass over Hyprland's blur layer
const PANEL_BG: Color = Color::rgba(0x06, 0x06, 0x09, 214);
const HEADER_BG: Color = Color::rgba(0x00, 0x00, 0x00, 232);
const PANEL_BORDER: Color = Color::rgba(0xff, 0xff, 0xff, 26);
const DOWNLOAD_BLUE: Color = Color::rgb(0x0a, 0x84, 0xff);
const DOWNLOAD_ICON: &str = "󰇚";

const SATELLITE_TOP: f32 = 42.0;

thread_local! {
    static SINKS_OPEN: Cell<bool> = const { Cell::new(false) };
    static CALENDAR_OPEN: Cell<bool> = const { Cell::new(false) };
}

pub fn on_open() {
    SINKS_OPEN.set(false);
    CALENDAR_OPEN.set(false);
    hardware::refresh();
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let overlay = Overlay::read();
    let progress = overlay.control_center.progress.value();
    let shown = overlay.control_center.shown;

    if progress <= 0.001 {
        return hidden_window();
    }

    let sinks_open = SINKS_OPEN.get();
    let calendar_open = CALENDAR_OPEN.get();

    let side_pad = satellites::SIZE + satellites::SIDE_GAP;
    let panel_width = MAX_PANEL_WIDTH.min((monitor.width as f32 - side_pad * 2.0 - 24.0).max(380.0));
    let inner_width = panel_width - PAD_X * 2.0;

    let mut sections: Vec<Box<dyn Widget>> = Vec::new();

    sections.push(Box::new(sliders::view(inner_width, sinks_open, || {
        let next = !SINKS_OPEN.get();
        if next {
            hardware::refresh_sinks();
            CALENDAR_OPEN.set(false);
        }
        SINKS_OPEN.set(next);
        // nudge overlay revision so the panel redraws immediately
        let _ = Overlay::write();
    })));

    let mut extra_h = 0.0;

    if sinks_open {
        let picker_h = sliders::sink_picker_height();
        extra_h += SECTION_GAP + picker_h;
        sections.push(Box::new(sliders::sink_picker(inner_width, || {
            SINKS_OPEN.set(false);
            let _ = Overlay::write();
        })));
    }

    sections.push(Box::new(media_card::view(&overlay, inner_width)));

    sections.push(Box::new(quick_actions::view(
        inner_width,
        calendar_open,
        || {
            let next = !CALENDAR_OPEN.get();
            if next {
                SINKS_OPEN.set(false);
            }
            CALENDAR_OPEN.set(next);
            let _ = Overlay::write();
        },
    )));

    if calendar_open {
        extra_h += SECTION_GAP + calendar_drawer::HEIGHT;
        sections.push(Box::new(calendar_drawer::view(&overlay, inner_width)));
    }

    drop(overlay);

    let body_h = PAD_TOP
        + sliders::ROW_HEIGHT
        + SECTION_GAP
        + media_card::HEIGHT
        + SECTION_GAP
        + quick_actions::HEIGHT
        + extra_h
        + PAD_BOTTOM;

    let panel_height = HEADER_HEIGHT + body_h;

    let side_col_h = satellites::SIZE * 3.0 + satellites::GAP * 2.0;
    let bottom_row_w = satellites::SIZE * 2.0 + satellites::GAP;
    let win_width = panel_width + side_pad * 2.0;
    let win_height = panel_height
        .max(SATELLITE_TOP + side_col_h)
        + satellites::BOTTOM_GAP
        + satellites::SIZE
        + 14.0;

    let panel_slide = -(panel_height + 16.0) * (1.0 - progress);
    let sat_opacity = ((progress - 0.15) / 0.85).clamp(0.0, 1.0);
    let sat_slide = -18.0 * (1.0 - progress);

    let header = notch_header(panel_width);

    let body = Rectangle::new()
        .width(panel_width)
        .height(body_h)
        .padding(Padding {
            top: PAD_TOP,
            right: PAD_X,
            bottom: PAD_BOTTOM,
            left: PAD_X,
        })
        .child(Column::new(sections).gap(SECTION_GAP));

    let panel = Rectangle::new()
        .width(panel_width)
        .height(panel_height)
        .radius_top_left(0.0)
        .radius_top_right(0.0)
        .radius_bottom_left(PANEL_RADIUS)
        .radius_bottom_right(PANEL_RADIUS)
        .fill(PANEL_BG)
        .border(1.0, PANEL_BORDER)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.45)
                .blur(26.0)
                .offset(0.0, 10.0),
        )
        .clip()
        .child(Column::new(children![header, body]).gap(0.0))
        .translate(side_pad, panel_slide);

    let left_sats = Rectangle::new()
        .width(satellites::SIZE)
        .height(side_col_h)
        .opacity(sat_opacity)
        .child(satellites::left_column())
        .translate(0.0, SATELLITE_TOP + sat_slide);

    let right_sats = Rectangle::new()
        .width(satellites::SIZE)
        .height(side_col_h)
        .opacity(sat_opacity)
        .child(satellites::right_column())
        .translate(side_pad + panel_width + satellites::SIDE_GAP, SATELLITE_TOP + sat_slide);

    let bottom_x = side_pad + (panel_width - bottom_row_w) / 2.0;
    let bottom_y = panel_height + satellites::BOTTOM_GAP + panel_slide;
    let bottom_sats = Rectangle::new()
        .width(bottom_row_w)
        .height(satellites::SIZE)
        .opacity(sat_opacity)
        .child(satellites::bottom_row())
        .translate(bottom_x, bottom_y);

    let input_regions = if shown {
        vec![
            InputArea {
                x: side_pad as i32,
                y: 0,
                width: panel_width.ceil() as i32,
                height: panel_height.ceil() as i32,
            },
            InputArea {
                x: 0,
                y: SATELLITE_TOP as i32,
                width: satellites::SIZE.ceil() as i32,
                height: side_col_h.ceil() as i32,
            },
            InputArea {
                x: (side_pad + panel_width + satellites::SIDE_GAP) as i32,
                y: SATELLITE_TOP as i32,
                width: satellites::SIZE.ceil() as i32,
                height: side_col_h.ceil() as i32,
            },
            InputArea {
                x: bottom_x as i32,
                y: (panel_height + satellites::BOTTOM_GAP) as i32,
                width: bottom_row_w.ceil() as i32,
                height: satellites::SIZE.ceil() as i32,
            },
        ]
    } else {
        Vec::new()
    };

    let left_margin = ((monitor.width as f32 - win_width) / 2.0).max(0.0) as i32;

    LayerWindow::new()
        .width(win_width)
        .height(win_height)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Left)
        .margin(Margin {
            top: 0,
            right: 0,
            bottom: 0,
            left: left_margin,
        })
        .layer(Layer::Overlay)
        .space(Zone::Ignore)
        .keyboard(if shown {
            Keyboard::OnDemand
        } else {
            Keyboard::None
        })
        .on_key(key_pressed)
        .namespace("amane-notch")
        .input_region(input_regions)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .opacity(Curtain::read().items.value())
                .child(Stack::new(children![panel, left_sats, right_sats, bottom_sats])),
        )
}

fn notch_header(width: f32) -> Rectangle {
    let download_btn = Rectangle::new()
        .width(34.0)
        .height(22.0)
        .radius(Full)
        .fill(DOWNLOAD_BLUE)
        .cursor(Pointer)
        .on_click(|button| {
            if button == Button::Left {
                hardware::open_downloads();
                Overlay::write().control_center.hide();
            }
        })
        .align_child(Center, Center)
        .child(
            Text::new(DOWNLOAD_ICON)
                .size(13.0)
                .font(fonts::NERD)
                .tight()
                .color(Color::WHITE),
        );

    Rectangle::new()
        .width(width)
        .height(HEADER_HEIGHT)
        .fill(HEADER_BG)
        .cursor(Pointer)
        .on_click(|button| {
            if button == Button::Left {
                Overlay::write().control_center.hide();
            }
        })
        .padding(Padding {
            top: 4.0,
            right: PAD_X,
            bottom: 0.0,
            left: PAD_X,
        })
        .align_child(End, Center)
        .child(Row::new(children![download_btn]).align(Center))
}

fn hidden_window() -> LayerWindow {
    LayerWindow::new()
        .width(1.0)
        .height(1.0)
        .align_vertical(Vertical::Top)
        .layer(Layer::Overlay)
        .space(Zone::Ignore)
        .namespace("amane-notch")
        .click_through()
        .visible(false)
        .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT))
}

pub fn key_pressed(key: Key) {
    if key != Key::Escape {
        return;
    }

    if SINKS_OPEN.get() {
        SINKS_OPEN.set(false);
        let _ = Overlay::write();
        return;
    }

    if CALENDAR_OPEN.get() {
        CALENDAR_OPEN.set(false);
        let _ = Overlay::write();
        return;
    }

    Overlay::write().control_center.hide();
}

// "toggle", "show" or "hide"
pub fn ipc(arguments: &[String]) -> String {
    let command = arguments.first().map(String::as_str).unwrap_or("toggle");

    let shown = Overlay::read().control_center.shown;

    let wanted = match command {
        "show" => true,
        "hide" => false,
        _ => !shown,
    };

    if wanted != shown {
        Overlay::toggle_control_center();
    }

    String::from("ok")
}
