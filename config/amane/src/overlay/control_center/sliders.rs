use amane::{
    Audio, Brightness, Button, Center, Color, Column, End, Full, Point, Pointer, Rectangle, Row,
    Scroll, Service, Stack, Start, Text, Weight, Widget, children,
};

use super::hardware::{self, NotchHardware};
use crate::fonts;
use crate::motion::{self, FAST_SPATIAL};

pub const ROW_HEIGHT: f32 = 28.0;
const TRACK_HEIGHT: f32 = 10.0;
const ICON_SIZE: f32 = 16.0;
const ICON_BOX: f32 = 20.0;
const GAP: f32 = 16.0;
const INNER_GAP: f32 = 8.0;
const CHEVRON_BOX: f32 = 20.0;

const TRACK_BG: Color = Color::rgba(0xff, 0xff, 0xff, 44);
const TRACK_FILL: Color = Color::WHITE;
const ICON_COLOR: Color = Color::rgba(0xff, 0xff, 0xff, 240);
const MUTED_COLOR: Color = Color::rgba(0xff, 0xff, 0xff, 130);
const CARD_BG: Color = Color::rgba(0xff, 0xff, 0xff, 18);
const CARD_BORDER: Color = Color::rgba(0xff, 0xff, 0xff, 24);
const ACTIVE_ROW: Color = Color::rgba(0xff, 0xff, 0xff, 34);

const STEP: i32 = 5;

const BRIGHTNESS_ICON: &str = "󰃠";
const KBD_ICON: &str = "󰌌";
const CHEVRON_DOWN: &str = "󰅀";
const CHEVRON_UP: &str = "󰅃";
const CHECK_ICON: &str = "󰄬";
const SINK_ICON: &str = "󰓃";

pub fn view(width: f32, sinks_open: bool, on_toggle_sinks: impl Fn() + 'static) -> Row {
    let hw = NotchHardware::read();
    let has_kbd = hw.kbd_device.is_some();
    let kbd_value = hw.kbd_value;
    let kbd_max = hw.kbd_max.max(1);
    drop(hw);

    let count = if has_kbd { 3.0 } else { 2.0 };
    let slot_width = (width - GAP * (count - 1.0)) / count;

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(volume_slider(
        slot_width,
        sinks_open,
        on_toggle_sinks,
    )));
    items.push(Box::new(brightness_slider(slot_width)));

    if has_kbd {
        items.push(Box::new(kbd_slider(slot_width, kbd_value, kbd_max)));
    }

    Row::new(items)
        .width(width)
        .height(ROW_HEIGHT)
        .gap(GAP)
        .align(Center)
}

fn volume_slider(width: f32, sinks_open: bool, on_toggle_sinks: impl Fn() + 'static) -> Row {
    let audio = Audio::read();
    let level = audio.volume();
    let muted = audio.muted();
    let ratio = if muted {
        0.0
    } else {
        f32::from(level) / 100.0
    };

    let icon = volume_icon(level, muted);
    let icon_color = if muted { MUTED_COLOR } else { ICON_COLOR };

    let track_width = (width - ICON_BOX - CHEVRON_BOX - INNER_GAP * 2.0).max(36.0);

    let icon_btn = Rectangle::new()
        .width(ICON_BOX)
        .height(ROW_HEIGHT)
        .cursor(Pointer)
        .on_click(|_| Audio::toggle_mute())
        .on_scroll(scroll_volume)
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(ICON_SIZE)
                .font(fonts::NERD)
                .tight()
                .color(icon_color),
        );

    let bar = pill_track(
        "notch:vol",
        track_width,
        ratio,
        move |point| {
            let pct = ((point.x / track_width).clamp(0.0, 1.0) * 100.0).round() as u8;
            if pct != Audio::read().volume() {
                Audio::set_volume(pct);
            }
        },
        scroll_volume,
    );

    let chevron = Rectangle::new()
        .width(CHEVRON_BOX)
        .height(ROW_HEIGHT)
        .radius(6.0)
        .cursor(Pointer)
        .on_click(move |_| on_toggle_sinks())
        .align_child(Center, Center)
        .child(
            Text::new(if sinks_open {
                CHEVRON_UP
            } else {
                CHEVRON_DOWN
            })
            .size(13.0)
            .font(fonts::NERD)
            .tight()
            .color(if sinks_open { ICON_COLOR } else { MUTED_COLOR }),
        );

    Row::new(children![icon_btn, bar, chevron])
        .width(width)
        .height(ROW_HEIGHT)
        .gap(INNER_GAP)
        .align(Center)
}

fn brightness_slider(width: f32) -> Row {
    let percent = Brightness::read().percent();
    let ratio = f32::from(percent) / 100.0;

    let track_width = (width - ICON_BOX - INNER_GAP).max(40.0);

    let icon_btn = Rectangle::new()
        .width(ICON_BOX)
        .height(ROW_HEIGHT)
        .on_scroll(scroll_brightness)
        .align_child(Center, Center)
        .child(
            Text::new(BRIGHTNESS_ICON)
                .size(ICON_SIZE)
                .font(fonts::NERD)
                .tight()
                .color(ICON_COLOR),
        );

    let bar = pill_track(
        "notch:bri",
        track_width,
        ratio,
        move |point| {
            let pct = ((point.x / track_width).clamp(0.01, 1.0) * 100.0).round() as u8;
            if pct != Brightness::read().percent() {
                Brightness::set(pct);
            }
        },
        scroll_brightness,
    );

    Row::new(children![icon_btn, bar])
        .width(width)
        .height(ROW_HEIGHT)
        .gap(INNER_GAP)
        .align(Center)
}

fn kbd_slider(width: f32, value: u32, max: u32) -> Row {
    let ratio = value as f32 / max as f32;
    let track_width = (width - ICON_BOX - INNER_GAP).max(40.0);

    let icon_btn = Rectangle::new()
        .width(ICON_BOX)
        .height(ROW_HEIGHT)
        .cursor(Pointer)
        .on_click(move |_| {
            let next = if value > 0 { 0 } else { max };
            hardware::set_kbd_backlight(next);
        })
        .on_scroll(move |scroll| scroll_kbd(scroll, value, max))
        .align_child(Center, Center)
        .child(
            Text::new(KBD_ICON)
                .size(ICON_SIZE)
                .font(fonts::NERD)
                .tight()
                .color(if value > 0 { ICON_COLOR } else { MUTED_COLOR }),
        );

    let bar = pill_track(
        "notch:kbd",
        track_width,
        ratio,
        move |point| {
            let next = ((point.x / track_width).clamp(0.0, 1.0) * max as f32).round() as u32;
            hardware::set_kbd_backlight(next);
        },
        move |scroll| scroll_kbd(scroll, value, max),
    );

    Row::new(children![icon_btn, bar])
        .width(width)
        .height(ROW_HEIGHT)
        .gap(INNER_GAP)
        .align(Center)
}

fn pill_track(
    id: &str,
    width: f32,
    ratio: f32,
    on_drag: impl Fn(Point) + 'static,
    on_scroll: impl Fn(Scroll) + 'static,
) -> Rectangle {
    let smoothed = motion::follow(id, ratio.clamp(0.0, 1.0), FAST_SPATIAL);
    let fill_w = (width * smoothed).clamp(0.0, width);

    let bg = Rectangle::new()
        .width(width)
        .height(TRACK_HEIGHT)
        .radius(Full)
        .fill(TRACK_BG)
        .clip()
        .child(
            Rectangle::new()
                .width(fill_w)
                .height(TRACK_HEIGHT)
                .radius(Full)
                .fill(TRACK_FILL),
        );

    Rectangle::new()
        .width(width)
        .height(ROW_HEIGHT)
        .cursor(Pointer)
        .on_drag(on_drag)
        .on_scroll(on_scroll)
        .align_child(Start, Center)
        .child(Stack::new(children![bg]).width(width).height(TRACK_HEIGHT))
}

pub fn sink_picker(width: f32, on_picked: impl Fn() + Clone + 'static) -> Rectangle {
    let sinks = NotchHardware::read().sinks.clone();
    let row_h = 34.0;
    let gap = 4.0;

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();

    if sinks.is_empty() {
        rows.push(Box::new(
            Rectangle::new()
                .width(width - 20.0)
                .height(row_h)
                .align_child(Start, Center)
                .child(
                    Text::new("No audio output devices found")
                        .size(12.0)
                        .font(fonts::BODY)
                        .color(MUTED_COLOR),
                ),
        ));
    } else {
        for sink in sinks {
            let name = sink.name.clone();
            let active = sink.active;
            let on_picked = on_picked.clone();

            let icon = Text::new(SINK_ICON)
                .size(14.0)
                .font(fonts::NERD)
                .tight()
                .color(if active { ICON_COLOR } else { MUTED_COLOR });

            let label = Rectangle::new()
                .width(width - 80.0)
                .height(row_h)
                .align_child(Start, Center)
                .child(
                    Text::new(sink.description)
                        .size(12.5)
                        .font(fonts::BODY)
                        .weight(if active {
                            Weight::SemiBold
                        } else {
                            Weight::Regular
                        })
                        .color(if active {
                            Color::WHITE
                        } else {
                            Color::rgba(0xff, 0xff, 0xff, 200)
                        })
                        .elide(),
                );

            let check = Rectangle::new()
                .width(18.0)
                .height(row_h)
                .align_child(End, Center)
                .child(
                    Text::new(if active { CHECK_ICON } else { "" })
                        .size(14.0)
                        .font(fonts::NERD)
                        .tight()
                        .color(Color::rgb(0x0a, 0x84, 0xff)),
                );

            let row = Rectangle::new()
                .width(width - 20.0)
                .height(row_h)
                .radius(10.0)
                .fill(if active { ACTIVE_ROW } else { Color::TRANSPARENT })
                .cursor(Pointer)
                .on_click(move |button| {
                    if button == Button::Left {
                        hardware::set_default_sink(&name);
                        on_picked();
                    }
                })
                .align_child(Start, Center)
                .padding(amane::Padding {
                    top: 0.0,
                    right: 10.0,
                    bottom: 0.0,
                    left: 10.0,
                })
                .child(
                    Row::new(children![icon, label, check])
                        .gap(10.0)
                        .align(Center),
                );

            rows.push(Box::new(row));
        }
    }

    let total_h = sink_picker_height();

    Rectangle::new()
        .width(width)
        .height(total_h)
        .radius(16.0)
        .fill(CARD_BG)
        .border(1.0, CARD_BORDER)
        .padding(amane::Padding {
            top: 8.0,
            right: 10.0,
            bottom: 8.0,
            left: 10.0,
        })
        .child(Column::new(rows).gap(gap))
}

pub fn sink_picker_height() -> f32 {
    let count = NotchHardware::read().sinks.len().max(1);
    let shown = count.min(5) as f32;
    16.0 + shown * 34.0 + (shown - 1.0).max(0.0) * 4.0
}

fn volume_icon(volume: u8, muted: bool) -> &'static str {
    if muted || volume == 0 {
        "󰖁"
    } else if volume < 35 {
        "󰕿"
    } else if volume < 70 {
        "󰖀"
    } else {
        "󰕾"
    }
}

fn scroll_volume(scroll: Scroll) {
    let current = i32::from(Audio::read().volume());
    let delta = if scroll.y < 0.0 { STEP } else { -STEP };
    Audio::set_volume((current + delta).clamp(0, 100) as u8);
}

fn scroll_brightness(scroll: Scroll) {
    let current = i32::from(Brightness::read().percent());
    let delta = if scroll.y < 0.0 { STEP } else { -STEP };
    Brightness::set((current + delta).clamp(1, 100) as u8);
}

fn scroll_kbd(scroll: Scroll, value: u32, max: u32) {
    let delta = if scroll.y < 0.0 { 1i32 } else { -1i32 };
    let next = (value as i32 + delta).clamp(0, max as i32) as u32;
    hardware::set_kbd_backlight(next);
}
