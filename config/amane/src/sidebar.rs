use std::f32::consts::TAU;

use amane::{
    Arc, Battery, Bluetooth, Canvas, Cap, Center, Circle, Color, Column, End, Full, Gradient,
    Horizontal, InputArea, Key, Keyboard, Layer, LayerWindow, Line, Margin, Monitor,
    Notifications, Padding, Parent, Pointer, Rectangle, Row, ScrollArea, Service, Shadow, Shape,
    SpaceBetween, Stack, Start, Text, Vertical, Weight, Widget, Zone, children,
};

use crate::bar;
use crate::clock::{self, Clock};
use crate::floating::Weather;
use crate::fonts;
use crate::motion;
use crate::settings::{self, Page as SettingsPage};
use crate::theme;

const DRAWER_WIDTH: f32 = 356.0;
const EDGE_MARGIN: f32 = 12.0;
const CARD_GAP: f32 = 12.0;
const CARD_RADIUS: f32 = 22.0;
const SLIDE_MS: u64 = 260;

// Far-right edge hover trigger width (in pixels)
const TRIGGER_W: f32 = 3.0;

const CARD_BG: Color = Color::rgba(0x14, 0x14, 0x18, 226);
const CARD_BORDER: Color = Color::rgba(0xff, 0xff, 0xff, 26);
const APPLE_RED: Color = Color::rgb(0xff, 0x45, 0x3a);
const APPLE_GREEN: Color = Color::rgb(0x30, 0xd1, 0x58);
const APPLE_ORANGE: Color = Color::rgb(0xff, 0x9f, 0x0a);
const MUTED: Color = Color::rgba(0xff, 0xff, 0xff, 145);

const MONTH_FULL: [&str; 12] = [
    "JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE",
    "JULY", "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER",
];

const WORLD_CITIES: [(&str, i64); 4] = [
    ("Cupertino", -8 * 3600),
    ("Tokyo", 9 * 3600),
    ("Sydney", 11 * 3600),
    ("Paris", 1 * 3600),
];

pub struct Sidebar {
    pub shown: bool,
}

impl Service for Sidebar {
    fn new() -> Self {
        Self { shown: false }
    }

    fn listen() {}
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let shown = Sidebar::read().shown;
    let progress = motion::follow("sidebar:slide", if shown { 1.0 } else { 0.0 }, SLIDE_MS);

    let top = bar::reserved_top() + 8.0;
    let height = (monitor.height as f32 - top - 12.0).max(320.0);

    if !shown && progress <= 0.005 {
        // Only a 3px invisible trigger along the far right edge receives pointer hover
        let trigger = Rectangle::new()
            .width(TRIGGER_W)
            .height(height)
            .fill(Color::TRANSPARENT)
            .on_hover(|inside| {
                if inside {
                    Sidebar::write().shown = true;
                }
            });

        return LayerWindow::new()
            .width(TRIGGER_W)
            .height(height)
            .align_vertical(Vertical::Top)
            .align_horizontal(Horizontal::Right)
            .margin(Margin {
                top: top as i32,
                right: 0,
                bottom: 0,
                left: 0,
            })
            .layer(Layer::Overlay)
            .space(Zone::Ignore)
            .keyboard(Keyboard::None)
            .namespace("amane-sidebar")
            .input_region(vec![InputArea {
                x: 0,
                y: 0,
                width: TRIGGER_W as i32,
                height: height as i32,
            }])
            .visible(true)
            .child(trigger);
    }

    let slide_x = (1.0 - progress) * (DRAWER_WIDTH + EDGE_MARGIN + 24.0);
    let win_w = DRAWER_WIDTH + EDGE_MARGIN;

    let clock = Clock::read();
    let content = build_cards(&clock, DRAWER_WIDTH);
    drop(clock);

    let scroll = ScrollArea::new("sidebar-widgets", content)
        .width(DRAWER_WIDTH)
        .height(height);

    let drawer = Rectangle::new()
        .width(DRAWER_WIDTH)
        .height(height)
        .translate(slide_x, 0.0)
        .child(scroll);

    LayerWindow::new()
        .width(win_w)
        .height(height)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Right)
        .margin(Margin {
            top: top as i32,
            right: 0,
            bottom: 0,
            left: 0,
        })
        .layer(Layer::Overlay)
        .space(Zone::Ignore)
        .keyboard(if shown { Keyboard::OnDemand } else { Keyboard::None })
        .on_key(|key| {
            if key == Key::Escape {
                Sidebar::write().shown = false;
            }
        })
        .namespace("amane-sidebar")
        .visible(true)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(Padding {
                    top: 0.0,
                    right: EDGE_MARGIN,
                    bottom: 0.0,
                    left: 0.0,
                })
                .child(drawer),
        )
}

fn build_cards(clock: &Clock, width: f32) -> Column {
    let close_row = Row::new(children![
        Text::new("Widgets")
            .size(12.0)
            .font(fonts::BODY)
            .weight(Weight::SemiBold)
            .color(MUTED),
        Rectangle::new()
            .width(24.0)
            .height(24.0)
            .radius(Full)
            .fill(Color::rgba(0xff, 0xff, 0xff, 22))
            .cursor(Pointer)
            .on_click(|_| Sidebar::write().shown = false)
            .align_child(Center, Center)
            .child(Text::new("󰅖").size(12.0).font(fonts::NERD).tight().color(Color::WHITE)),
    ])
    .width(width)
    .justify(SpaceBetween)
    .align(Center);

    let edit_btn = Rectangle::new()
        .width(120.0)
        .height(30.0)
        .radius(Full)
        .fill(Color::rgba(0x1e, 0x1e, 0x26, 210))
        .border(1.0, CARD_BORDER)
        .cursor(Pointer)
        .on_click(|_| {
            Sidebar::write().shown = false;
            settings::open_on(SettingsPage::Floating);
        })
        .align_child(Center, Center)
        .child(
            Text::new("Edit Widgets")
                .size(11.5)
                .font(fonts::BODY)
                .weight(Weight::Medium)
                .color(Color::WHITE),
        );

    let edit_wrap = Rectangle::new()
        .width(width)
        .height(38.0)
        .align_child(Center, Center)
        .child(edit_btn);

    Column::new(children![
        close_row,
        date_events_card(clock, width),
        clock_calendar_row(clock, width),
        batteries_card(width),
        world_clocks_card(clock, width),
        weather_card(width),
        edit_wrap,
    ])
    .gap(CARD_GAP)
    .align(Center)
}

fn glass_card(width: f32, height: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .radius(CARD_RADIUS)
        .fill(CARD_BG)
        .border(1.0, CARD_BORDER)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.32)
                .blur(16.0)
                .offset(0.0, 6.0),
        )
        .clip()
}

fn date_events_card(clock: &Clock, width: f32) -> Rectangle {
    let (_, _, day) = clock.today();
    let weekday = clock.weekday_name().to_uppercase();

    let left = Column::new(children![
        Text::new(weekday)
            .size(11.5)
            .font(fonts::BODY)
            .weight(Weight::Bold)
            .color(APPLE_RED),
        Text::new(day.to_string())
            .size(44.0)
            .font(fonts::BODY)
            .weight(Weight::Light)
            .tight()
            .color(Color::WHITE),
    ])
    .gap(2.0)
    .align(Start);

    let notifs = Notifications::read();
    let list = notifs.list();
    let right_items: Vec<Box<dyn Widget>> = if list.is_empty() {
        vec![
            Box::new(
                Text::new("No Events Today")
                    .size(12.5)
                    .font(fonts::BODY)
                    .weight(Weight::Medium)
                    .color(MUTED),
            ),
            Box::new(
                Text::new("All caught up")
                    .size(11.0)
                    .font(fonts::BODY)
                    .color(Color::rgba(0xff, 0xff, 0xff, 95)),
            ),
        ]
    } else {
        let mut out: Vec<Box<dyn Widget>> = vec![Box::new(
            Text::new("RECENT")
                .size(10.0)
                .font(fonts::BODY)
                .weight(Weight::Bold)
                .color(MUTED),
        )];
        for n in list.iter().take(2) {
            let pill = Rectangle::new()
                .width(196.0)
                .height(24.0)
                .radius(6.0)
                .fill(Color::rgba(0x0a, 0x84, 0xff, 64))
                .padding(Padding {
                    top: 0.0,
                    right: 8.0,
                    bottom: 0.0,
                    left: 8.0,
                })
                .align_child(Start, Center)
                .child(
                    Text::new(n.summary())
                        .size(11.0)
                        .font(fonts::BODY)
                        .weight(Weight::Medium)
                        .color(Color::WHITE)
                        .elide(),
                );
            out.push(Box::new(pill));
        }
        out
    };
    drop(notifs);

    glass_card(width, 108.0)
        .padding(Padding {
            top: 16.0,
            right: 18.0,
            bottom: 16.0,
            left: 18.0,
        })
        .child(
            Row::new(children![left, Column::new(right_items).gap(6.0).align(Start)])
                .width(width - 36.0)
                .justify(SpaceBetween)
                .align(Center),
        )
}

fn clock_calendar_row(clock: &Clock, width: f32) -> Row {
    let half = (width - CARD_GAP) / 2.0;

    let analog = glass_card(half, 170.0)
        .align_child(Center, Center)
        .child(analog_dial(clock.local_secs(), 138.0, true));

    let cal = mini_calendar(clock, half, 170.0);

    Row::new(children![analog, cal]).gap(CARD_GAP).align(Center)
}

fn analog_dial(secs_since_epoch: i64, size: f32, light_face: bool) -> Canvas {
    let day_secs = secs_since_epoch.rem_euclid(86_400) as f32;
    let sec = day_secs % 60.0;
    let min = (day_secs / 60.0) % 60.0;
    let hour = (day_secs / 3600.0) % 12.0;

    let c = size / 2.0;
    let r = size / 2.0 - 2.0;

    let face = if light_face {
        Color::rgb(0xfc, 0xfc, 0xfc)
    } else {
        Color::rgb(0x1f, 0x1f, 0x24)
    };
    let ink = if light_face {
        Color::rgb(0x11, 0x11, 0x11)
    } else {
        Color::rgb(0xf5, 0xf5, 0xf5)
    };
    let tick_col = if light_face {
        Color::rgba(0x00, 0x00, 0x00, 90)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 90)
    };

    let mut shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle::new().center(c, c).radius(r).fill(face))];

    for i in 0..12 {
        let angle = (i as f32 / 12.0) * TAU - TAU / 4.0;
        let inner = if i % 3 == 0 { r * 0.76 } else { r * 0.84 };
        let outer = r * 0.92;
        shapes.push(Box::new(
            Line::new()
                .from(c + angle.cos() * inner, c + angle.sin() * inner)
                .to(c + angle.cos() * outer, c + angle.sin() * outer)
                .stroke(if i % 3 == 0 { 2.0 } else { 1.2 }, tick_col)
                .cap(Cap::Round),
        ));
    }

    let h_ang = (hour / 12.0) * TAU - TAU / 4.0;
    let m_ang = (min / 60.0) * TAU - TAU / 4.0;
    let s_ang = (sec / 60.0) * TAU - TAU / 4.0;

    shapes.push(Box::new(
        Line::new()
            .from(c, c)
            .to(c + h_ang.cos() * r * 0.48, c + h_ang.sin() * r * 0.48)
            .stroke((size * 0.042).max(2.0), ink)
            .cap(Cap::Round),
    ));
    shapes.push(Box::new(
        Line::new()
            .from(c, c)
            .to(c + m_ang.cos() * r * 0.72, c + m_ang.sin() * r * 0.72)
            .stroke((size * 0.030).max(1.6), ink)
            .cap(Cap::Round),
    ));
    shapes.push(Box::new(
        Line::new()
            .from(c, c)
            .to(c + s_ang.cos() * r * 0.80, c + s_ang.sin() * r * 0.80)
            .stroke((size * 0.015).max(1.0), APPLE_ORANGE)
            .cap(Cap::Round),
    ));
    shapes.push(Box::new(Circle::new().center(c, c).radius((size * 0.035).max(2.0)).fill(APPLE_ORANGE)));

    Canvas::new().width(size).height(size).shapes(shapes)
}

fn mini_calendar(clock: &Clock, width: f32, height: f32) -> Rectangle {
    let (year, month, today) = clock.today();
    let month_title = MONTH_FULL[(month - 1).clamp(0, 11) as usize];

    let first_days = clock::days_since_1970(year, month, 1);
    // 1970-01-01 was Thursday (4); Sunday = 0
    let start_col = (first_days + 4).rem_euclid(7);
    let next_month_days = if month == 12 {
        clock::days_since_1970(year + 1, 1, 1)
    } else {
        clock::days_since_1970(year, month + 1, 1)
    };
    let dim = (next_month_days - first_days).clamp(28, 31);

    let cell = (width - 24.0) / 7.0;

    let mut rows: Vec<Box<dyn Widget>> = vec![Box::new(
        Text::new(month_title)
            .size(10.5)
            .font(fonts::BODY)
            .weight(Weight::Bold)
            .color(APPLE_RED),
    )];

    let mut header_cells: Vec<Box<dyn Widget>> = Vec::new();
    for letter in ["S", "M", "T", "W", "T", "F", "S"] {
        header_cells.push(Box::new(
            Rectangle::new()
                .width(cell)
                .height(14.0)
                .align_child(Center, Center)
                .child(
                    Text::new(letter)
                        .size(9.5)
                        .font(fonts::BODY)
                        .weight(Weight::SemiBold)
                        .color(MUTED),
                ),
        ));
    }
    rows.push(Box::new(Row::new(header_cells).align(Center)));

    let mut day_num = 1 - start_col;
    for _ in 0..6 {
        if day_num > dim {
            break;
        }
        let mut cells: Vec<Box<dyn Widget>> = Vec::new();
        for _ in 0..7 {
            let in_month = day_num >= 1 && day_num <= dim;
            let is_today = day_num == today;
            let txt = if in_month { day_num.to_string() } else { String::new() };
            cells.push(Box::new(
                Rectangle::new()
                    .width(cell)
                    .height(18.0)
                    .align_child(Center, Center)
                    .child(
                        Rectangle::new()
                            .width(17.0)
                            .height(17.0)
                            .radius(Full)
                            .fill(if is_today { APPLE_RED } else { Color::TRANSPARENT })
                            .align_child(Center, Center)
                            .child(
                                Text::new(txt)
                                    .size(10.0)
                                    .font(fonts::BODY)
                                    .weight(if is_today { Weight::Bold } else { Weight::Medium })
                                    .tight()
                                    .color(Color::WHITE),
                            ),
                    ),
            ));
            day_num += 1;
        }
        rows.push(Box::new(Row::new(cells).align(Center)));
    }

    glass_card(width, height)
        .padding(Padding {
            top: 14.0,
            right: 12.0,
            bottom: 12.0,
            left: 12.0,
        })
        .child(Column::new(rows).gap(3.0).align(Start))
}

fn batteries_card(width: f32) -> Rectangle {
    let bat = Battery::read();
    let bat_pct = if bat.present() { bat.percent() } else { 100 };
    let bat_color = if bat.charging() || bat_pct > 25 {
        APPLE_GREEN
    } else {
        APPLE_RED
    };

    let bt = Bluetooth::read();
    let connected_bt: Vec<String> = bt
        .devices()
        .iter()
        .filter(|d| d.connected())
        .map(|d| d.name().to_string())
        .take(3)
        .collect();

    let mut slots: Vec<Box<dyn Widget>> = Vec::new();
    slots.push(Box::new(battery_ring(
        f32::from(bat_pct) / 100.0,
        bat_color,
        "󰌢",
        &format!("{bat_pct}%"),
    )));

    for i in 0..3 {
        if let Some(name) = connected_bt.get(i) {
            let short = name.chars().take(7).collect::<String>();
            slots.push(Box::new(battery_ring(
                0.85,
                APPLE_GREEN,
                "󰋋",
                &short,
            )));
        } else {
            slots.push(Box::new(empty_ring()));
        }
    }

    glass_card(width, 108.0)
        .padding(Padding {
            top: 14.0,
            right: 18.0,
            bottom: 12.0,
            left: 18.0,
        })
        .align_child(Center, Center)
        .child(
            Row::new(slots)
                .width(width - 36.0)
                .justify(SpaceBetween)
                .align(Center),
        )
}

fn battery_ring(value: f32, color: Color, glyph: &str, label: &str) -> Column {
    let size = 56.0;
    let middle = size / 2.0;
    let ring = Canvas::new().width(size).height(size).shapes(vec![
        Box::new(
            Arc::new()
                .center(middle, middle)
                .radius(24.0)
                .stroke(5.0, Color::rgba(0xff, 0xff, 0xff, 34)),
        ),
        Box::new(
            Arc::new()
                .center(middle, middle)
                .radius(24.0)
                .sweep(360.0 * value.clamp(0.0, 1.0))
                .stroke(5.0, color)
                .cap(Cap::Round),
        ),
    ]);

    let icon = Rectangle::new()
        .width(size)
        .height(size)
        .align_child(Center, Center)
        .child(Text::new(glyph).size(20.0).font(fonts::NERD).tight().color(Color::WHITE));

    Column::new(children![
        Stack::new(children![ring, icon]).width(size).height(size),
        Text::new(label)
            .size(11.5)
            .font(fonts::BODY)
            .weight(Weight::Medium)
            .color(Color::WHITE),
    ])
    .gap(5.0)
    .align(Center)
}

fn empty_ring() -> Column {
    let size = 56.0;
    let ring = Canvas::new().width(size).height(size).shapes(vec![Box::new(
        Arc::new()
            .center(size / 2.0, size / 2.0)
            .radius(24.0)
            .stroke(5.0, Color::rgba(0xff, 0xff, 0xff, 26)),
    )]);

    Column::new(children![ring, Rectangle::new().width(10.0).height(14.0)])
        .gap(5.0)
        .align(Center)
}

fn world_clocks_card(clock: &Clock, width: f32) -> Rectangle {
    let utc = clock.utc_secs();
    let local_off = clock.offset_secs();

    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    for (city, off) in WORLD_CITIES {
        let city_secs = utc + off;
        let hour = (city_secs.div_euclid(3600)).rem_euclid(24);
        let daytime = (6..18).contains(&hour);

        let diff_min = (off - local_off) / 60;
        let diff_sign = if diff_min >= 0 { "+" } else { "-" };
        let dh = diff_min.abs() / 60;
        let dm = diff_min.abs() % 60;
        let diff_label = format!("{diff_sign}{dh}:{dm:02}");

        items.push(Box::new(
            Column::new(children![
                analog_dial(city_secs, 64.0, daytime),
                Text::new(city)
                    .size(11.0)
                    .font(fonts::BODY)
                    .weight(Weight::SemiBold)
                    .color(Color::WHITE),
                Text::new(diff_label)
                    .size(10.0)
                    .font(fonts::BODY)
                    .color(MUTED),
            ])
            .gap(4.0)
            .align(Center),
        ));
    }

    glass_card(width, 130.0)
        .padding(Padding {
            top: 14.0,
            right: 16.0,
            bottom: 12.0,
            left: 16.0,
        })
        .align_child(Center, Center)
        .child(
            Row::new(items)
                .width(width - 32.0)
                .justify(SpaceBetween)
                .align(Center),
        )
}

fn weather_card(width: f32) -> Rectangle {
    let weather = Weather::read();
    let temp = weather
        .temperature
        .map(|t| format!("{t:.0}°"))
        .unwrap_or_else(|| String::from("–°"));
    let place = if weather.place.is_empty() {
        String::from("Set Location")
    } else {
        weather.place.clone()
    };
    let hl = format!(
        "H:{}°  L:{}°",
        weather.high.map(|t| format!("{t:.0}")).unwrap_or_else(|| String::from("–")),
        weather.low.map(|t| format!("{t:.0}")).unwrap_or_else(|| String::from("–"))
    );

    let bg = Gradient::linear(
        180.0,
        [
            (0.0, Color::rgb(0x28, 0x62, 0xb8)),
            (1.0, Color::rgb(0x4b, 0x89, 0xd8)),
        ],
    );

    let left = Column::new(children![
        Text::new(place)
            .size(13.0)
            .font(fonts::BODY)
            .weight(Weight::SemiBold)
            .color(Color::WHITE),
        Text::new(temp)
            .size(44.0)
            .font(fonts::BODY)
            .weight(Weight::Light)
            .tight()
            .color(Color::WHITE),
    ])
    .gap(2.0)
    .align(Start);

    let right = Column::new(children![
        Text::new(weather.icon())
            .size(26.0)
            .font(fonts::NERD)
            .tight()
            .color(Color::rgb(0xff, 0xd6, 0x0a)),
        Text::new(weather.condition())
            .size(12.5)
            .font(fonts::BODY)
            .weight(Weight::Medium)
            .color(Color::WHITE),
        Text::new(hl)
            .size(11.0)
            .font(fonts::BODY)
            .color(Color::rgba(0xff, 0xff, 0xff, 210)),
    ])
    .gap(3.0)
    .align(End);

    let footer = Row::new(children![
        Text::new(format!(
            "Humidity {}%",
            weather.humidity.map(|h| format!("{h:.0}")).unwrap_or_else(|| String::from("–"))
        ))
        .size(11.0)
        .font(fonts::BODY)
        .color(Color::rgba(0xff, 0xff, 0xff, 220)),
        Text::new(format!(
            "UV {}",
            weather.uv_index.map(|u| format!("{u:.1}")).unwrap_or_else(|| String::from("–"))
        ))
        .size(11.0)
        .font(fonts::BODY)
        .color(Color::rgba(0xff, 0xff, 0xff, 220)),
        Text::new(format!(
            "AQI {}",
            weather.air_quality.map(|a| format!("{a:.0}")).unwrap_or_else(|| String::from("–"))
        ))
        .size(11.0)
        .font(fonts::BODY)
        .color(Color::rgba(0xff, 0xff, 0xff, 220)),
    ])
    .width(width - 36.0)
    .justify(SpaceBetween)
    .align(Center);

    let _ = theme::current();

    Rectangle::new()
        .width(width)
        .height(136.0)
        .radius(CARD_RADIUS)
        .fill(bg)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.30)
                .blur(16.0)
                .offset(0.0, 6.0),
        )
        .padding(Padding {
            top: 16.0,
            right: 18.0,
            bottom: 14.0,
            left: 18.0,
        })
        .child(
            Column::new(children![
                Row::new(children![left, right])
                    .width(width - 36.0)
                    .justify(SpaceBetween)
                    .align(Center),
                footer,
            ])
            .height(106.0)
            .justify(SpaceBetween),
        )
}

pub fn ipc(arguments: &[String]) -> String {
    let cmd = arguments.first().map(String::as_str).unwrap_or("toggle");
    let mut s = Sidebar::write();
    match cmd {
        "show" => s.shown = true,
        "hide" => s.shown = false,
        _ => s.shown = !s.shown,
    }
    String::from("ok")
}
