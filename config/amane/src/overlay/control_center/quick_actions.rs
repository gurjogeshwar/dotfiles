use amane::{Center, Color, Column, Full, Pointer, Rectangle, Row, Service, Text, Weight, children};

use super::hardware;
use crate::fonts;
use crate::overlay::Overlay;
use crate::toggles::{self, Toggles};

pub const HEIGHT: f32 = 76.0;

const CIRCLE_SIZE: f32 = 48.0;
const LABEL_COLOR: Color = Color::WHITE;
const INACTIVE_BG: Color = Color::rgba(0xff, 0xff, 0xff, 34);
const INACTIVE_ICON: Color = Color::WHITE;
const AWAKE_ACTIVE_BG: Color = Color::rgb(0xff, 0xd6, 0x0a);
const AWAKE_ACTIVE_ICON: Color = Color::rgb(0x11, 0x11, 0x11);
const ACTIVE_BLUE_BG: Color = Color::rgb(0x0a, 0x84, 0xff);

const COFFEE_ICON: &str = "󰅶";
const CALENDAR_ICON: &str = "󰃭";
const SCRATCHPAD_ICON: &str = "󰠮";

pub fn view(width: f32, calendar_open: bool, on_toggle_calendar: impl Fn() + 'static) -> Row {
    let keep_awake = Toggles::read().keep_awake;

    let slot_w = width / 3.0;

    let awake_btn = action_circle(
        slot_w,
        COFFEE_ICON,
        "Keep awake",
        if keep_awake {
            AWAKE_ACTIVE_BG
        } else {
            INACTIVE_BG
        },
        if keep_awake {
            AWAKE_ACTIVE_ICON
        } else {
            INACTIVE_ICON
        },
        |_| toggles::toggle_keep_awake(),
    );

    let calendar_btn = action_circle(
        slot_w,
        CALENDAR_ICON,
        "Calendar",
        if calendar_open {
            ACTIVE_BLUE_BG
        } else {
            INACTIVE_BG
        },
        INACTIVE_ICON,
        move |_| on_toggle_calendar(),
    );

    let scratch_btn = action_circle(
        slot_w,
        SCRATCHPAD_ICON,
        "Scratchpad",
        INACTIVE_BG,
        INACTIVE_ICON,
        |_| {
            hardware::toggle_scratchpad();
            Overlay::write().control_center.hide();
        },
    );

    Row::new(children![awake_btn, calendar_btn, scratch_btn])
        .width(width)
        .height(HEIGHT)
        .align(Center)
}

fn action_circle(
    slot_width: f32,
    icon: &str,
    label: &str,
    bg: Color,
    fg: Color,
    on_click: impl Fn(amane::Button) + 'static,
) -> Rectangle {
    let circle = Rectangle::new()
        .width(CIRCLE_SIZE)
        .height(CIRCLE_SIZE)
        .radius(Full)
        .fill(bg)
        .cursor(Pointer)
        .on_click(on_click)
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(21.0)
                .font(fonts::NERD)
                .tight()
                .color(fg),
        );

    let caption = Text::new(label)
        .size(12.5)
        .font(fonts::BODY)
        .weight(Weight::SemiBold)
        .color(LABEL_COLOR);

    Rectangle::new()
        .width(slot_width)
        .height(HEIGHT)
        .align_child(Center, Center)
        .child(Column::new(children![circle, caption]).gap(8.0).align(Center))
}
