use std::time::Duration;

use amane::{
    Center, Color, Column, End, Full, Image, Media, MediaPlayer, Padding, Pointer, Rectangle, Row,
    Service, SpaceBetween, Start, Text, Weight, Widget, children,
};

use super::{art, player};
use crate::fonts;
use crate::overlay::Overlay;

pub const HEIGHT: f32 = 88.0;

const CARD_RADIUS: f32 = 18.0;
const ART_SIZE: f32 = 58.0;
const ART_RADIUS: f32 = 12.0;

const CARD_BG: Color = Color::rgba(0xff, 0xff, 0xff, 14);
const CARD_BORDER: Color = Color::rgba(0xff, 0xff, 0xff, 22);
const ART_FALLBACK_BG: Color = Color::rgba(0xff, 0xff, 0xff, 24);
const TITLE_COLOR: Color = Color::WHITE;
const SUB_COLOR: Color = Color::rgba(0xff, 0xff, 0xff, 155);
const CONTROL_DIM: Color = Color::rgba(0xff, 0xff, 0xff, 185);
const TRACK_BG: Color = Color::rgba(0xff, 0xff, 0xff, 34);
const TRACK_FILL: Color = Color::rgba(0xff, 0xff, 0xff, 230);

const EMPTY_ICON: &str = "󰝚";
const PREV_ICON: &str = "󰒮";
const PLAY_ICON: &str = "󰐊";
const PAUSE_ICON: &str = "󰏤";
const NEXT_ICON: &str = "󰒭";
const SWITCH_NEXT: &str = "󰅂";

pub fn view(overlay: &Overlay, width: f32) -> Rectangle {
    let media = Media::read();
    let active = player::shown(&media, overlay);
    let several = media.players().len() > 1;

    let playing = active.is_some_and(MediaPlayer::playing);
    let has_track = active.is_some_and(|p| !p.title().is_empty());

    let (title, artist) = match active {
        Some(p) if !p.title().is_empty() => (
            p.title().to_string(),
            if p.artist().is_empty() {
                p.identity().to_string()
            } else {
                p.artist().to_string()
            },
        ),
        _ => (
            String::from("Nothing playing"),
            String::from("Start Spotify or a video"),
        ),
    };

    let position = active.map_or(Duration::ZERO, MediaPlayer::position);
    let length = active.map_or(Duration::ZERO, MediaPlayer::length);
    let progress = if length.is_zero() {
        0.0
    } else {
        (position.as_secs_f32() / length.as_secs_f32()).clamp(0.0, 1.0)
    };

    let player_name = active.map_or("", MediaPlayer::name).to_string();

    let cover = album_art(active.map_or("", MediaPlayer::art_url));

    let switch_btn_w = if several { 24.0 } else { 0.0 };
    let controls_w = 112.0 + switch_btn_w;
    let text_w = (width - 32.0 - ART_SIZE - 14.0 - controls_w - 14.0).max(80.0);

    let mut meta_lines: Vec<Box<dyn Widget>> = vec![
        Box::new(
            Rectangle::new()
                .width(text_w)
                .height(21.0)
                .align_child(Start, Center)
                .child(
                    Text::new(title)
                        .size(14.5)
                        .font(fonts::BODY)
                        .weight(Weight::SemiBold)
                        .color(TITLE_COLOR)
                        .elide(),
                ),
        ),
        Box::new(
            Rectangle::new()
                .width(text_w)
                .height(17.0)
                .align_child(Start, Center)
                .child(
                    Text::new(artist)
                        .size(12.5)
                        .font(fonts::BODY)
                        .weight(Weight::Regular)
                        .color(SUB_COLOR)
                        .elide(),
                ),
        ),
    ];

    if has_track && !length.is_zero() {
        meta_lines.push(Box::new(
            Rectangle::new()
                .width(text_w)
                .height(3.0)
                .radius(Full)
                .fill(TRACK_BG)
                .clip()
                .child(
                    Rectangle::new()
                        .width((text_w * progress).max(0.0))
                        .height(3.0)
                        .radius(Full)
                        .fill(TRACK_FILL),
                ),
        ));
    }

    let meta = Column::new(meta_lines).gap(4.0).align(Start);

    let left = Row::new(children![cover, meta]).gap(14.0).align(Center);

    let controls = playback_controls(&player_name, playing, has_track, several);

    let row = Row::new(children![left, controls])
        .width(width - 32.0)
        .height(HEIGHT - 24.0)
        .justify(SpaceBetween)
        .align(Center);

    Rectangle::new()
        .width(width)
        .height(HEIGHT)
        .radius(CARD_RADIUS)
        .fill(CARD_BG)
        .border(1.0, CARD_BORDER)
        .padding(Padding {
            top: 12.0,
            right: 16.0,
            bottom: 12.0,
            left: 16.0,
        })
        .align_child(Center, Center)
        .child(row)
}

fn album_art(url: &str) -> Rectangle {
    let slot = Rectangle::new()
        .width(ART_SIZE)
        .height(ART_SIZE)
        .radius(ART_RADIUS)
        .fill(ART_FALLBACK_BG)
        .clip();

    if let Some(path) = art::path(url)
        && Image::loaded(&path)
    {
        let px = (ART_SIZE * 2.0) as u32;
        return slot.fill(Image::cover(path).thumbnail(px, px));
    }

    slot.align_child(Center, Center).child(
        Text::new(EMPTY_ICON)
            .size(24.0)
            .font(fonts::NERD)
            .tight()
            .color(SUB_COLOR),
    )
}

fn playback_controls(player_name: &str, playing: bool, enabled: bool, several: bool) -> Row {
    let prev_name = player_name.to_string();
    let play_name = player_name.to_string();
    let next_name = player_name.to_string();

    let side_color = if enabled {
        CONTROL_DIM
    } else {
        Color::rgba(0xff, 0xff, 0xff, 75)
    };
    let main_color = if enabled {
        Color::WHITE
    } else {
        Color::rgba(0xff, 0xff, 0xff, 110)
    };

    let mut buttons: Vec<Box<dyn Widget>> = vec![
        Box::new(
            Rectangle::new()
                .width(30.0)
                .height(34.0)
                .radius(10.0)
                .cursor(Pointer)
                .on_click(move |_| {
                    if enabled {
                        player::control(&prev_name, MediaPlayer::previous);
                    }
                })
                .align_child(Center, Center)
                .child(
                    Text::new(PREV_ICON)
                        .size(18.0)
                        .font(fonts::NERD)
                        .tight()
                        .color(side_color),
                ),
        ),
        Box::new(
            Rectangle::new()
                .width(40.0)
                .height(40.0)
                .radius(Full)
                .fill(Color::rgba(0xff, 0xff, 0xff, if enabled { 24 } else { 10 }))
                .cursor(Pointer)
                .on_click(move |_| {
                    if enabled {
                        player::control(&play_name, MediaPlayer::play_pause);
                    }
                })
                .align_child(Center, Center)
                .child(
                    Text::new(if playing { PAUSE_ICON } else { PLAY_ICON })
                        .size(22.0)
                        .font(fonts::NERD)
                        .tight()
                        .color(main_color),
                ),
        ),
        Box::new(
            Rectangle::new()
                .width(30.0)
                .height(34.0)
                .radius(10.0)
                .cursor(Pointer)
                .on_click(move |_| {
                    if enabled {
                        player::control(&next_name, MediaPlayer::next);
                    }
                })
                .align_child(Center, Center)
                .child(
                    Text::new(NEXT_ICON)
                        .size(18.0)
                        .font(fonts::NERD)
                        .tight()
                        .color(side_color),
                ),
        ),
    ];

    if several {
        buttons.push(Box::new(
            Rectangle::new()
                .width(22.0)
                .height(30.0)
                .radius(8.0)
                .cursor(Pointer)
                .on_click(|_| player::switch(1))
                .align_child(End, Center)
                .child(
                    Text::new(SWITCH_NEXT)
                        .size(16.0)
                        .font(fonts::NERD)
                        .tight()
                        .color(SUB_COLOR),
                ),
        ));
    }

    Row::new(buttons).gap(4.0).align(Center)
}
