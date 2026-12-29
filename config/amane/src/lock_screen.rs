mod curtain;
mod logind;
mod password;

use std::thread;

use amane::{
    Battery, Bluetooth, Center, Color, Column, End, Image, LayerWindow, Link, Lock, Media,
    Monitor, Network, Notifications, Padding, Parent, Rectangle, Row, Service, Stack, Text, Weight,
    children,
};

use crate::clock::Clock;
use crate::fonts;
use crate::motion::{self, DEFAULT_SPATIAL};
use crate::settings::Settings;
use crate::wallpaper::Wallpaper;

pub use curtain::Curtain;
pub use logind::Logind;

use password::Typing;

const WHITE: Color = Color::rgb(0xf7, 0xf7, 0xf7);

// the wallpaper is darkened this much, so white text reads on any picture
pub const DIM: u8 = 122;

const LOCK_ICON: &str = "󰌾";

// on every monitor while the session is locked
pub fn view(monitor: &Monitor) -> LayerWindow {
    let width = monitor.width as f32;
    let height = monitor.height as f32;

    let background = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Image::cover(&Wallpaper::read().shown));

    let dim = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Color::rgba(0, 0, 0, DIM));

    // the compositor sizes lock screens to the monitor, so the window's own size is never used
    LayerWindow::new().width(1.0).height(1.0).child(Stack::new(children![
        background,
        dim,
        status_strip(width),
        clock(width, height),
        media_line(width, height),
        unlock(width, height),
    ]))
}

// top-right battery, Wi-Fi, Bluetooth, and unread notification indicators
fn status_strip(width: f32) -> Rectangle {
    let mut parts: Vec<Box<dyn amane::Widget>> = Vec::new();

    let unread = Notifications::read().list().len();
    if unread > 0 {
        parts.push(Box::new(
            Text::new(format!("󰂚 {unread}"))
                .size(13.0)
                .font(fonts::NERD)
                .color(Color::rgba(0xff, 0xff, 0xff, 0xd9)),
        ));
    }

    let bt = Bluetooth::read();
    if bt.powered() {
        let icon = if bt.devices().iter().any(|d| d.connected()) {
            "󰂱"
        } else {
            "󰂯"
        };
        parts.push(Box::new(
            Text::new(icon)
                .size(14.0)
                .font(fonts::NERD)
                .color(Color::rgba(0xff, 0xff, 0xff, 0xd9)),
        ));
    }

    let net = Network::read();
    let wifi_icon = match net.link() {
        Link::Offline => "󰖪",
        Link::Wired => "󰈀",
        _ => "󰤨",
    };
    parts.push(Box::new(
        Text::new(wifi_icon)
            .size(14.0)
            .font(fonts::NERD)
            .color(Color::rgba(0xff, 0xff, 0xff, 0xd9)),
    ));

    let bat = Battery::read();
    if bat.present() {
        let label = format!(
            "{} {}%",
            if bat.charging() { "󰚥" } else { "󰁹" },
            bat.percent()
        );
        parts.push(Box::new(
            Text::new(label)
                .size(13.0)
                .font(fonts::NERD)
                .color(Color::rgba(0xff, 0xff, 0xff, 0xd9)),
        ));
    }

    Rectangle::new()
        .width(width)
        .height(44.0)
        .padding(Padding {
            top: 14.0,
            right: 24.0,
            bottom: 0.0,
            left: 24.0,
        })
        .align_child(End, Center)
        .child(Row::new(parts).gap(14.0).align(Center))
}

// compact now-playing caption under the clock when media is active
fn media_line(width: f32, height: f32) -> Rectangle {
    let media = Media::read();
    let title = media.title();
    if title.is_empty() {
        return Rectangle::new().width(1.0).height(1.0);
    }
    let artist = media.artist();
    let text = if artist.is_empty() {
        format!("󰎈  {title}")
    } else {
        format!("󰎈  {title} — {artist}")
    };

    Rectangle::new()
        .width(width)
        .height(26.0)
        .translate(0.0, height * 0.43)
        .align_child(Center, Center)
        .child(
            Text::new(text)
                .size(13.0)
                .font(fonts::NERD)
                .color(Color::rgba(0xff, 0xff, 0xff, 0xcc)),
        )
}

// the time, big, with the date under it (respects lock_clock_style setting)
fn clock(width: f32, height: f32) -> Rectangle {
    let clock = Clock::read();
    let style = Settings::read().text("lock_clock_style").to_string();

    let (time_size, weight) = match style.as_str() {
        "bold" => ((width * 0.09).clamp(96.0, 136.0), Weight::Bold),
        "compact" => ((width * 0.055).clamp(58.0, 84.0), Weight::Medium),
        _ => ((width * 0.075).clamp(78.0, 112.0), Weight::SemiBold),
    };

    let column = Column::new(children![
        Text::new(clock.time(false))
            .size(time_size)
            .font(fonts::BODY)
            .weight(weight)
            .color(WHITE),
        Text::new(clock.date())
            .size(16.0)
            .font(fonts::BODY)
            .color(Color::rgba(0xff, 0xff, 0xff, 0xd9)),
    ])
    .gap(2.0)
    .align(Center);

    let top = (height * 0.18).max(72.0);

    Rectangle::new()
        .width(width)
        .height(time_size * 1.4 + 24.0)
        .translate(0.0, top)
        .align_child(Center, Center)
        .child(column)
}

/*
 * the password block rises in once a key is pressed; until then only a
 * hint at the bottom says what to do
 */
fn unlock(width: f32, height: f32) -> Stack {
    let lock = Lock::read();

    let awake = Typing::read().typing || lock.checking() || lock.failed();

    let shown = motion::follow("lock:awake", if awake { 1.0 } else { 0.0 }, DEFAULT_SPATIAL);

    let block = Rectangle::new()
        .width(width)
        .height(password::HEIGHT)
        .translate(0.0, height * 0.52 + 10.0 * (1.0 - shown))
        .opacity(shown)
        .align_child(Center, Center)
        .child(password::view(&lock));

    let hint = Text::new(format!("{LOCK_ICON}   Type your password to unlock"))
        .size(11.0)
        .font(fonts::BODY)
        .color(Color::rgba(0xff, 0xff, 0xff, 0xb8));

    let hint = Rectangle::new()
        .width(width)
        .height(20.0)
        .translate(0.0, height - 48.0)
        .opacity(1.0 - shown)
        .align_child(Center, Center)
        .child(hint);

    Stack::new(children![block, hint]).width(width).height(height)
}

// locks the session, the same as `loginctl lock-session`
pub fn ipc(_arguments: &[String]) -> String {
    thread::spawn(logind::start);

    String::from("ok")
}
