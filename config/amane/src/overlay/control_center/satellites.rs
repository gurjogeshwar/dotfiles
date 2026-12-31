use amane::{
    Button, Center, Color, Column, Full, Media, Pointer, Rectangle, Row, Service, Shadow, Text,
    children,
};

use super::hardware;
use super::player;
use crate::fonts;
use crate::mixer;
use crate::overlay::{Overlay, launcher, utility::Page};
use crate::recorder;
use crate::settings;
use crate::switcher;
use crate::timers;

pub const SIZE: f32 = 44.0;
pub const GAP: f32 = 12.0;
pub const SIDE_GAP: f32 = 14.0;
pub const BOTTOM_GAP: f32 = 14.0;

const BG: Color = Color::rgba(0x0a, 0x0a, 0x0d, 214);
const BORDER: Color = Color::rgba(0xff, 0xff, 0xff, 32);
const ACTIVE_RED: Color = Color::rgb(0xff, 0x45, 0x3a);
const ACTIVE_BLUE: Color = Color::rgb(0x0a, 0x84, 0xff);
const ICON_COLOR: Color = Color::WHITE;

// nerd font glyphs mirroring the 2 macOS notch screenshots
const APPS_ICON: &str = "󰀻";
const TIMER_ICON: &str = "󰔛";
const RECORD_ICON: &str = "󰍬";
const SETTINGS_ICON: &str = "󰒓";
const VOLUME_ICON: &str = "󰕾";
const SWITCHER_ICON: &str = "󰕮";
const MUSIC_ICON: &str = "󰎈";
const NOTE_ICON: &str = "󰠮";

pub fn left_column() -> Column {
    let timer_active = timers::stopwatch_status().is_some();
    let rec_active = recorder::status().is_some();

    Column::new(children![
        circle_btn(APPS_ICON, BG, |button| {
            if button == Button::Left {
                launcher::ipc(&["toggle".into()]);
            }
        }),
        circle_btn(
            TIMER_ICON,
            if timer_active { ACTIVE_BLUE } else { BG },
            |button| {
                if button == Button::Right {
                    timers::reset_stopwatch();
                } else {
                    timers::toggle_stopwatch();
                }
            },
        ),
        circle_btn(
            RECORD_ICON,
            if rec_active { ACTIVE_RED } else { BG },
            |_| {
                Overlay::toggle_utility_page(Page::Record);
            },
        ),
    ])
    .gap(GAP)
    .align(Center)
}

pub fn right_column() -> Column {
    Column::new(children![
        circle_btn(SETTINGS_ICON, BG, |_| {
            Overlay::write().control_center.hide();
            settings::ipc(&[]);
        }),
        circle_btn(VOLUME_ICON, BG, |_| {
            Overlay::write().control_center.hide();
            mixer::ipc(&[]);
        }),
        circle_btn(SWITCHER_ICON, BG, |_| {
            Overlay::write().control_center.hide();
            switcher::ipc(&["toggle".into()]);
        }),
    ])
    .gap(GAP)
    .align(Center)
}

pub fn bottom_row() -> Row {
    Row::new(children![
        circle_btn(MUSIC_ICON, BG, |_| {
            let count = Media::read().players().len();
            if count > 1 {
                player::switch(1);
            } else if count == 0 {
                Overlay::write().control_center.hide();
                amane::spawn("spotify >/dev/null 2>&1");
            } else {
                Media::play_pause();
            }
        }),
        circle_btn(NOTE_ICON, BG, |_| {
            hardware::toggle_scratchpad();
            Overlay::write().control_center.hide();
        }),
    ])
    .gap(GAP)
    .align(Center)
}

fn circle_btn(icon: &str, bg: Color, on_click: impl Fn(Button) + 'static) -> Rectangle {
    Rectangle::new()
        .width(SIZE)
        .height(SIZE)
        .radius(Full)
        .fill(bg)
        .border(1.0, BORDER)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.32)
                .blur(12.0)
                .offset(0.0, 4.0),
        )
        .cursor(Pointer)
        .on_click(on_click)
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(18.0)
                .font(fonts::NERD)
                .tight()
                .color(ICON_COLOR),
        )
}
