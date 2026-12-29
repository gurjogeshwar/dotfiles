use std::env;

use amane::{Color, Parent, Rectangle};

use crate::theme::{self, Theme};

// Clean dark-neutral macOS menu bar frost over compositor blur
const LIGHT_FILL: f32 = 0.42;
const DARK_FILL: f32 = 0.36;

// Very subtle bottom edge line without harsh glowing seam
const LIGHT_HIGHLIGHT: f32 = 0.18;
const DARK_HIGHLIGHT: f32 = 0.12;

// Minimal tint so the bar stays neutral across bright wallpapers
const TINT: f32 = 0.02;

/*
 * the glass background of the bar. The layer uses the `amane-bar` namespace,
 * which windows.lua blurs behind the bar; this shader draws the frosted fill,
 * highlights and slow liquid reflection on top of that blur.
 */
pub fn view(theme: &Theme, height: f32, bottom: bool) -> Rectangle {
    let alpha = if theme.light { LIGHT_FILL } else { DARK_FILL };
    let highlight = if theme.light {
        LIGHT_HIGHLIGHT
    } else {
        DARK_HIGHLIGHT
    };

    let values = vec![
        channels(theme::with_opacity(theme.background, alpha)),
        channels(theme.accent),
        [1.0, 1.0, 1.0, 1.0],
        [if bottom { 1.0 } else { 0.0 }, highlight, TINT, 0.0],
    ];

    Rectangle::new()
        .width(Parent)
        .height(height)
        .shader(shader_path())
        .shader_values(values)
}

fn channels(color: Color) -> [f32; 4] {
    [
        f32::from(color.red()) / 255.0,
        f32::from(color.green()) / 255.0,
        f32::from(color.blue()) / 255.0,
        f32::from(color.alpha()) / 255.0,
    ]
}

// the shader lives next to the config's src folder
fn shader_path() -> String {
    let home = env::var("HOME").expect("failed to find home: HOME is not set");

    format!("{home}/.config/amane/shaders/glass.wgsl")
}
