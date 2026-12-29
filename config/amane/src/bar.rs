mod active_window;
mod center;
mod global_menu;
mod motion;
mod notch;
pub mod pill;
mod reveal;
mod ring;
mod star;
mod system;
mod timer;
mod workspaces;

use amane::{
    Center as AlignCenter, Color, Full, Layer, LayerWindow, Monitor, Parent, Rectangle, Row,
    Service, Stack, Vertical, Zone, children,
};

use crate::lock_screen::Curtain;
use crate::motion::{self as shell_motion, DEFAULT_SPATIAL};
use crate::settings::Settings;
use crate::theme;

use reveal::Reveal;

const CORNER_RADIUS: f32 = 16.0;

pub const ITEM_HEIGHT: f32 = 24.0;

// what is left of an auto-hidden bar, for the pointer to find
const TRIGGER: f32 = 2.0;

pub fn height() -> f32 {
    Settings::read().number("bar_height")
}

pub fn reserved() -> f32 {
    if Settings::read().flag("bar_auto_hide") {
        return 0.0;
    }

    height()
}

pub fn reserved_top() -> f32 {
    if Settings::read().text("bar_position") == "bottom" {
        return 0.0;
    }

    reserved()
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let theme = theme::current();

    let settings = Settings::read();

    let height = settings.number("bar_height");
    let bottom = settings.text("bar_position") == "bottom";
    let hides = settings.flag("bar_auto_hide");
    let transparent = settings.flag("bar_transparent") && !settings.flag("reduce_transparency");
    let show_notch = settings.flag("bar_notch");

    drop(settings);

    let target = if !hides || Reveal::read().inside { 1.0 } else { 0.0 };
    let shown = shell_motion::follow(&format!("bar:{}", monitor.name), target, DEFAULT_SPATIAL);

    let window_height = (height * shown).max(TRIGGER);

    // three equal thirds keep the notch / center section mathematically dead-center
    let third = monitor.width as f32 / 3.0;

    let middle = if show_notch {
        // True MacBook notch sits flush against the top edge of the menu bar
        let v_align: amane::Align = if bottom { amane::End.into() } else { amane::Start.into() };
        Rectangle::new()
            .width(third)
            .height(Parent)
            .align_child(AlignCenter, v_align)
            .child(notch::view(&theme, third - 16.0))
    } else {
        Rectangle::new()
            .width(third)
            .height(Parent)
            .align_child(AlignCenter, AlignCenter)
            .child(center::view(&theme, third))
    };

    let sections = Row::new(children![
        workspaces::view(monitor, &theme, third),
        middle,
        system::view(&theme, third),
    ]);

    let background: Rectangle = if transparent {
        // lickintosh-style liquid glass menu bar: compositor blur behind the
        // layer, then the shader's frosted fill, moving refraction and rim
        crate::glass::view(&theme, height, bottom)
    } else {
        // classic rounded-corner opaque bar
        let rounded = Rectangle::new()
            .width(Parent)
            .height(height + CORNER_RADIUS)
            .radius(CORNER_RADIUS)
            .fill(theme.background);

        if bottom {
            rounded.translate(0.0, -CORNER_RADIUS)
        } else {
            rounded
        }
    };

    let content = Rectangle::new()
        .width(Parent)
        .height(height)
        .child(sections);

    let hidden = height - window_height;
    let slide = if bottom { 0.0 } else { -hidden };

    let bar = Stack::new(children![background, content])
        .width(Parent)
        .height(height);

    let edge = if bottom {
        Vertical::Bottom
    } else {
        Vertical::Top
    };

    let space = if hides { Zone::Ignore } else { Zone::Reserve };

    let behind = if hides || transparent {
        Color::TRANSPARENT
    } else {
        Color::BLACK
    };

    LayerWindow::new()
        .width(Full)
        .height(window_height)
        .align_vertical(edge)
        .layer(Layer::Top)
        .space(space)
        // Hyprland blurs this layer behind the glass; see config/hypr/windows.lua
        .namespace("amane-bar")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(behind)
                .opacity(Curtain::read().items.value())
                .clip()
                .on_hover(reveal::hover)
                .child(
                    Rectangle::new()
                        .width(Parent)
                        .height(height)
                        .translate(0.0, slide)
                        .child(bar),
                ),
        )
}
