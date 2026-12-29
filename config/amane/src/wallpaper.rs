mod blurred;
pub mod picker;
mod reveal;
mod shuffle;
mod state;
pub mod video;

use std::sync::atomic::Ordering;

use amane::{
    Color, Full, Image, Layer, LayerWindow, Monitor, Parent, Rectangle, Service, Shadow, Stack,
    Zone,
};

use crate::bar;
use crate::lock_screen::{self, Curtain};
use crate::settings::Settings;
use crate::theme;

pub use blurred::blurred;
pub use shuffle::Shuffle;
pub use state::{Wallpaper, choose};

// only seen while the wallpaper rises in, the screen mask rounds the corners after that
const FRAME_RADIUS: f32 = 28.0;

// the rounded edge of the area below the bar, the same as the screen mask's
pub const SCREEN_RADIUS: f32 = 16.0;

const SHADOW: Color = Color::rgba(0, 0, 0, 0x50);
const SHADOW_BLUR: f32 = 8.0;

// under everything, taking no clicks; niri also shows it behind the overview
pub fn view(monitor: &Monitor) -> LayerWindow {
    let theme = theme::current();

    if video::active() {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .layer(Layer::Background)
            .space(Zone::Ignore)
            .namespace("wallpaper")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    }

    let wallpaper = Wallpaper::read();

    let curtain = Curtain::read();

    // square once the screen mask fades for a lock, matching the lock screen
    let radius = FRAME_RADIUS * curtain.items.value();

    let width = monitor.width as f32;
    let height = monitor.height as f32;

    let backdrop = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme.background)
        .opacity(wallpaper.backdrop.value());

    if Image::loaded(&wallpaper.shown) {
        state::DRAWN.store(true, Ordering::Relaxed);
    }

    let below = (1.0 - wallpaper.rise.value()) * height;

    let mut frame = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .radius(radius)
        .fill(Image::cover(&wallpaper.shown))
        .translate(0.0, below);

    if let Some(incoming) = &wallpaper.incoming {
        let center = (wallpaper.center.0 * width, wallpaper.center.1 * height);

        let progress = wallpaper.reveal.value();

        // a fade lays the whole new picture on top and brings it in
        if Settings::read().text("wallpaper_transition") == "fade" {
            let picture = Rectangle::new()
                .width(Parent)
                .height(Parent)
                .radius(radius)
                .fill(Image::cover(incoming))
                .opacity(progress);

            frame = frame.child(picture);
        } else {
            frame = frame.child(reveal::view(incoming, center, progress, width, height));
        }
    }

    let settings = Settings::read();
    let glass_bar = settings.flag("bar_transparent") && !settings.flag("reduce_transparency");
    drop(settings);

    let mut stack_children: Vec<Box<dyn amane::Widget>> = vec![Box::new(backdrop), Box::new(frame)];

    if !glass_bar {
        // pressed into the area below the bar, so its edge reads as the screen's edge
        let shadow = Rectangle::new()
            .width(Parent)
            .height(height - bar::reserved())
            .translate(0.0, bar::reserved_top())
            .radius(SCREEN_RADIUS)
            .shadow(Shadow::inner(SHADOW).blur(SHADOW_BLUR))
            .opacity(curtain.items.value());
        stack_children.push(Box::new(shadow));
    }

    let dim = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(Color::rgba(0, 0, 0, lock_screen::DIM))
        .opacity(curtain.dark.value());

    stack_children.push(Box::new(dim));

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Background)
        .space(Zone::Ignore)
        .namespace("wallpaper")
        .click_through()
        .child(Stack::new(stack_children).width(Parent).height(Parent))
}
