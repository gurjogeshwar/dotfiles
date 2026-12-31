use amane::{
    Center, Color, Column, Full, Padding, Pointer, Rectangle, Row, Service, SpaceBetween,
    Start, Text, Weight, Widget, children,
};

use crate::clock::{self, Clock};
use crate::fonts;
use crate::overlay::Overlay;

pub const HEIGHT: f32 = 228.0;

const CARD_BG: Color = Color::rgba(0xff, 0xff, 0xff, 16);
const CARD_BORDER: Color = Color::rgba(0xff, 0xff, 0xff, 22);
const NAV_BG: Color = Color::rgba(0xff, 0xff, 0xff, 26);
const TODAY_BG: Color = Color::rgb(0x0a, 0x84, 0xff);
const TEXT_MAIN: Color = Color::WHITE;
const TEXT_MUTED: Color = Color::rgba(0xff, 0xff, 0xff, 120);
const TEXT_DIM: Color = Color::rgba(0xff, 0xff, 0xff, 65);

const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const PREV_ICON: &str = "󰁍";
const NEXT_ICON: &str = "󰁔";

pub fn view(overlay: &Overlay, width: f32) -> Rectangle {
    let inner_w = width - 28.0;
    let today = Clock::read().today();
    let offset = overlay.calendar_month;

    let (ty, tm, td) = today;
    let month_idx = ty * 12 + (tm - 1) + offset;
    let year = month_idx.div_euclid(12);
    let month = month_idx.rem_euclid(12) + 1;

    let title_text = format!("{} {year}", MONTHS[(month - 1) as usize]);

    let mut title = Rectangle::new()
        .width(inner_w - 68.0)
        .height(26.0)
        .align_child(Start, Center)
        .child(
            Text::new(title_text)
                .size(14.0)
                .font(fonts::BODY)
                .weight(Weight::SemiBold)
                .color(TEXT_MAIN),
        );

    if offset != 0 {
        title = title
            .cursor(Pointer)
            .on_click(|_| Overlay::write().calendar_month = 0);
    }

    let nav = Row::new(children![
        nav_button(PREV_ICON, -1),
        nav_button(NEXT_ICON, 1),
    ])
    .gap(6.0);

    let header = Row::new(children![title, nav])
        .width(inner_w)
        .height(26.0)
        .justify(SpaceBetween)
        .align(Center);

    let cell_w = inner_w / 7.0;
    let mut weekday_cells: Vec<Box<dyn Widget>> = Vec::new();
    for day_name in WEEKDAYS {
        weekday_cells.push(Box::new(
            Rectangle::new()
                .width(cell_w)
                .height(16.0)
                .align_child(Center, Center)
                .child(
                    Text::new(day_name)
                        .size(10.0)
                        .font(fonts::BODY)
                        .weight(Weight::Medium)
                        .color(TEXT_MUTED),
                ),
        ));
    }

    let first = clock::days_since_1970(year, month, 1);
    let weekday = (first + 4).rem_euclid(7);
    let start = first - weekday;
    let today_days = clock::days_since_1970(ty, tm, td);

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();
    for week in 0..6 {
        let mut cells: Vec<Box<dyn Widget>> = Vec::new();
        for dow in 0..7 {
            let d = start + week * 7 + dow;
            let (_, dm, dd) = clock::civil_date(d);
            let is_today = d == today_days;
            let is_month = dm == month;

            let badge = Rectangle::new()
                .width(24.0)
                .height(22.0)
                .radius(Full)
                .fill(if is_today {
                    TODAY_BG
                } else {
                    Color::TRANSPARENT
                })
                .align_child(Center, Center)
                .child(
                    Text::new(dd.to_string())
                        .size(11.0)
                        .font(fonts::BODY)
                        .weight(if is_today {
                            Weight::Bold
                        } else {
                            Weight::Regular
                        })
                        .color(if is_today {
                            Color::WHITE
                        } else if is_month {
                            TEXT_MAIN
                        } else {
                            TEXT_DIM
                        }),
                );

            cells.push(Box::new(
                Rectangle::new()
                    .width(cell_w)
                    .height(24.0)
                    .align_child(Center, Center)
                    .child(badge),
            ));
        }
        rows.push(Box::new(Row::new(cells)));
    }

    let body = Column::new(children![
        header,
        Row::new(weekday_cells),
        Column::new(rows).gap(1.0),
    ])
    .gap(5.0);

    Rectangle::new()
        .width(width)
        .height(HEIGHT)
        .radius(18.0)
        .fill(CARD_BG)
        .border(1.0, CARD_BORDER)
        .padding(Padding {
            top: 12.0,
            right: 14.0,
            bottom: 12.0,
            left: 14.0,
        })
        .align_child(Start, Center)
        .child(body)
}

fn nav_button(icon: &str, step: i64) -> Rectangle {
    Rectangle::new()
        .width(26.0)
        .height(26.0)
        .radius(8.0)
        .fill(NAV_BG)
        .cursor(Pointer)
        .on_click(move |_| Overlay::write().calendar_month += step)
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(13.0)
                .font(fonts::NERD)
                .tight()
                .color(TEXT_MAIN),
        )
}
