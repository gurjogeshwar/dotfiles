use std::cell::{Cell, RefCell};
use std::time::Instant;

use amane::{
    Button, Center, Color, Full, Image, Media, Padding, Parent, Pointer, Rectangle, Row, Service,
    Shadow, SpaceBetween, Start, Text, Weight, Widget, children,
};

use super::pill;
use crate::fonts;
use crate::motion::{self, Glide};
use crate::overlay::{Overlay, utility::Page};
use crate::pomodoro;
use crate::recorder;
use crate::theme::Theme;
use crate::timers;
use crate::toggles;

// true macOS compact activity pill geometry
const IDLE_WIDTH: f32 = 116.0;
const MEDIA_IDLE_WIDTH: f32 = 152.0;
const MAX_PEEK_WIDTH: f32 = 276.0;

const DURATION: u64 = 340;
const WAVE_BARS: [f32; 4] = [2.4, 3.1, 2.0, 2.8];

const NOTCH_BG: Color = Color::rgb(0x00, 0x00, 0x00);
const NOTCH_TEXT: Color = Color::WHITE;
const NOTCH_MUTED: Color = Color::rgba(0xff, 0xff, 0xff, 165);

const RECORDING_DOT: &str = "\u{f0765}";
const MEDIA_ICON: &str = "󰎈";

#[derive(Clone, PartialEq)]
enum Kind {
    Recording(String),
    Countdown(String),
    Stopwatch(String),
    Timer(String),
    GameMode,
    Alarm(String),
    Media { label: String, playing: bool, art: String },
    Idle,
}

thread_local! {
    static HOVERED: Cell<bool> = const { Cell::new(false) };
    static WIDTH: RefCell<Option<Glide>> = const { RefCell::new(None) };
    static START: Instant = Instant::now();
}

// dynamic island / notch pill ported from lickintosh's NotchPill.qml
pub fn view(theme: &Theme, max_width: f32) -> Rectangle {
    let kind = current_kind();
    let hovered = HOVERED.get();

    // Don't draw a dead black block on the menu bar when nothing is active;
    // only appear for media, recording, timer, stopwatch, alarm, or Game Mode.
    if matches!(kind, Kind::Idle) {
        return Rectangle::new().width(1.0).height(1.0);
    }

    let peek = hovered;

    let limit = max_width.min(MAX_PEEK_WIDTH).max(IDLE_WIDTH);

    let target_width = match &kind {
        Kind::Recording(time) => {
            let text_w = pill::text_width(time, 12.0);
            (10.0 + 10.0 + 7.0 + text_w + 14.0).clamp(108.0, limit)
        }
        Kind::Countdown(time) => {
            let text_w = pill::text_width(time, 12.0);
            (10.0 + 12.0 + 7.0 + text_w + 14.0).clamp(112.0, limit)
        }
        Kind::Stopwatch(time) => {
            let text_w = pill::text_width(time, 12.0);
            (10.0 + 12.0 + 7.0 + text_w + 14.0).clamp(112.0, limit)
        }
        Kind::Timer(time) => {
            let text_w = pill::text_width(time, 12.0);
            (10.0 + 12.0 + 7.0 + text_w + 14.0).clamp(112.0, limit)
        }
        Kind::GameMode => 142.0_f32.min(limit),
        Kind::Alarm(hm) => {
            let text_w = pill::text_width(hm, 12.0);
            (10.0 + 14.0 + 7.0 + text_w + 14.0).clamp(108.0, limit)
        }
        Kind::Media { label, .. } => {
            if peek {
                let text_w = pill::text_width(label, 12.0);
                (10.0 + 14.0 + 8.0 + text_w + 8.0 + 18.0 + 10.0).clamp(MEDIA_IDLE_WIDTH, limit)
            } else {
                MEDIA_IDLE_WIDTH.min(limit)
            }
        }
        Kind::Idle => {
            if hovered {
                138.0_f32.min(limit)
            } else {
                IDLE_WIDTH.min(limit)
            }
        }
    };

    let width = WIDTH.with_borrow_mut(|slot| {
        let glide = slot.get_or_insert_with(|| motion::spatial(target_width, DURATION));
        glide.to(target_width);
        glide.value()
    });

    let body = match &kind {
        Kind::Recording(time) => recording_content(time, theme),
        Kind::Countdown(time) => badge_content("󰔛", time, theme.accent),
        Kind::Stopwatch(time) => badge_content("󰅐", time, theme.success),
        Kind::Timer(time) => timer_content(time, theme),
        Kind::GameMode => badge_content("󰊗", "Game Mode", theme.danger),
        Kind::Alarm(hm) => badge_content("󰀠", hm, theme.accent),
        Kind::Media { label, playing, art } => {
            media_content(label, *playing, art, peek, width, theme)
        }
        Kind::Idle => idle_content(hovered, theme),
    };

    let click_kind = kind.clone();

    Rectangle::new()
        .width(width)
        .height(22.0)
        .radius(Full)
        .fill(NOTCH_BG)
        .shadow(
            Shadow::drop(Color::BLACK)
                .opacity(0.28)
                .blur(6.0)
                .offset(0.0, 1.0),
        )
        .clip()
        .cursor(Pointer)
        .on_hover(|inside| HOVERED.set(inside))
        .on_click(move |button| handle_click(button, &click_kind))
        .padding(Padding {
            top: 0.0,
            right: 10.0,
            bottom: 0.0,
            left: 10.0,
        })
        .align_child(Center, Center)
        .child(body)
}

fn current_kind() -> Kind {
    if let Some(time) = recorder::status() {
        return Kind::Recording(time);
    }

    if let Some(time) = timers::countdown_status() {
        return Kind::Countdown(time);
    }

    if let Some(time) = timers::stopwatch_status() {
        return Kind::Stopwatch(time);
    }

    if let Some(time) = pomodoro::status() {
        return Kind::Timer(time);
    }

    if toggles::Toggles::read().game_mode {
        return Kind::GameMode;
    }

    if let Some(hm) = timers::alarm_status() {
        return Kind::Alarm(hm);
    }

    let media = Media::read();
    let title = media.title();

    if !title.is_empty() {
        let artist = media.artist();
        let label = if artist.is_empty() {
            String::from(title)
        } else {
            format!("{title} — {artist}")
        };

        return Kind::Media {
            label,
            playing: media.playing(),
            art: String::from(media.art_url()),
        };
    }

    Kind::Idle
}

fn handle_click(button: Button, kind: &Kind) {
    match kind {
        Kind::Recording(_) => {
            if button == Button::Right {
                Overlay::toggle_control_center();
            } else {
                Overlay::toggle_utility_page(Page::Record);
            }
        }
        Kind::Countdown(_) => {
            if button == Button::Right {
                Overlay::toggle_control_center();
            } else {
                timers::clear_countdown();
            }
        }
        Kind::Stopwatch(_) => {
            if button == Button::Right {
                Overlay::toggle_control_center();
            } else {
                timers::toggle_stopwatch();
            }
        }
        Kind::Timer(_) => {
            if button == Button::Right {
                Overlay::toggle_control_center();
            } else {
                pomodoro::toggle();
            }
        }
        Kind::GameMode => {
            if button == Button::Right {
                Overlay::toggle_control_center();
            } else {
                toggles::toggle_game_mode();
            }
        }
        Kind::Alarm(_) => {
            if button == Button::Right {
                Overlay::toggle_control_center();
            } else {
                timers::set_alarm("off");
            }
        }
        Kind::Media { .. } => {
            if button == Button::Right || button == Button::Middle {
                Media::play_pause();
            } else {
                Overlay::toggle_control_center();
            }
        }
        Kind::Idle => Overlay::toggle_control_center(),
    }
}

fn badge_content(icon: &str, text: &str, color: Color) -> Row {
    let glyph = Text::new(icon)
        .size(12.0)
        .font(fonts::NERD)
        .tight()
        .color(color);

    let label = Text::new(text)
        .size(12.0)
        .font(fonts::BODY)
        .weight(Weight::Medium)
        .color(NOTCH_TEXT);

    Row::new(children![glyph, label]).gap(7.0).align(Center)
}

fn recording_content(time: &str, theme: &Theme) -> Row {
    let dot = Text::new(RECORDING_DOT)
        .size(9.0)
        .font(fonts::NERD)
        .tight()
        .color(theme.danger);

    let label = Text::new(format!("REC  {time}"))
        .size(12.0)
        .font(fonts::BODY)
        .weight(Weight::Medium)
        .color(NOTCH_TEXT);

    Row::new(children![dot, label]).gap(7.0).align(Center)
}

fn timer_content(time: &str, theme: &Theme) -> Row {
    let icon = if pomodoro::running() {
        pomodoro::PLAY_ICON
    } else {
        pomodoro::PAUSE_ICON
    };

    let glyph = Text::new(icon)
        .size(12.0)
        .font(fonts::NERD)
        .tight()
        .color(theme.accent);

    let label = Text::new(time)
        .size(12.0)
        .font(fonts::BODY)
        .weight(Weight::Medium)
        .color(NOTCH_TEXT);

    Row::new(children![glyph, label]).gap(7.0).align(Center)
}

fn media_content(
    label: &str,
    playing: bool,
    art: &str,
    peek: bool,
    pill_width: f32,
    theme: &Theme,
) -> Row {
    let cover = art_badge(art, theme);
    let bars = equalizer(playing, theme);

    let inner = (pill_width - 20.0).max(40.0);

    if peek {
        let text_width = (inner - 14.0 - 18.0 - 16.0).max(24.0);
        let text = Rectangle::new()
            .width(text_width)
            .height(Parent)
            .align_child(Start, Center)
            .child(
                Text::new(label)
                    .size(11.5)
                    .font(fonts::BODY)
                    .weight(Weight::Medium)
                    .color(NOTCH_TEXT)
                    .elide(),
            );

        Row::new(children![cover, text, bars])
            .width(inner)
            .gap(8.0)
            .justify(SpaceBetween)
            .align(Center)
    } else {
        Row::new(children![cover, bars])
            .width(inner)
            .justify(SpaceBetween)
            .align(Center)
    }
}

fn art_badge(art: &str, theme: &Theme) -> Rectangle {
    let base = Rectangle::new()
        .width(14.0)
        .height(14.0)
        .radius(4.0)
        .clip();

    if let Some(path) = crate::overlay::control_center::art::path(art)
        && Image::loaded(&path)
    {
        return base.fill(Image::cover(path).thumbnail(28, 28));
    }

    base.fill(Color::rgba(0xff, 0xff, 0xff, 22))
        .align_child(Center, Center)
        .child(
            Text::new(MEDIA_ICON)
                .size(10.0)
                .font(fonts::NERD)
                .tight()
                .color(theme.accent),
        )
}

// 4-bar equalizer wave inspired by lickintosh's NotchPill.qml
fn equalizer(playing: bool, theme: &Theme) -> Row {
    let animated = playing && !motion::reduced();

    let elapsed = if animated {
        amane::request_frame();
        START.with(|s| s.elapsed().as_secs_f32())
    } else {
        0.0
    };

    let color = if playing { NOTCH_TEXT } else { NOTCH_MUTED };

    let mut bars: Vec<Box<dyn Widget>> = Vec::new();

    for (index, speed) in WAVE_BARS.iter().enumerate() {
        let height = if animated {
            let phase = elapsed * speed * 1.9 + index as f32 * 1.35;
            4.0 + (phase.sin() * 0.5 + 0.5) * 9.0
        } else {
            4.0
        };

        let bar_color = if playing && index == 1 {
            theme.accent
        } else {
            color
        };

        bars.push(Box::new(
            Rectangle::new()
                .width(2.5)
                .height(height)
                .radius(Full)
                .fill(bar_color),
        ));
    }

    Row::new(bars)
        .width(16.0)
        .height(14.0)
        .gap(2.0)
        .justify(Center)
        .align(Center)
}

fn idle_content(hovered: bool, theme: &Theme) -> Row {
    if hovered {
        let dot = Rectangle::new()
            .width(5.0)
            .height(5.0)
            .radius(Full)
            .fill(theme.accent);
        let label = Text::new("Control Center")
            .size(10.5)
            .font(fonts::BODY)
            .weight(Weight::Medium)
            .color(NOTCH_TEXT);

        Row::new(children![dot, label]).gap(6.0).align(Center)
    } else {
        // Clean pure-black MacBook notch with no distracting indicator when idle
        Row::new(children![Rectangle::new().width(1.0).height(1.0)]).align(Center)
    }
}
