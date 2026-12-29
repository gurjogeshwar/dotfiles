use amane::{Color, Full, Layer, LayerWindow, Mask, Monitor, Parent, Rectangle, Service, Zone};

use crate::lock_screen::Curtain;
use crate::settings::Settings;
use crate::theme;
use crate::wallpaper::SCREEN_RADIUS;

/*
 * the bar's color with a rounded hole the size of the area below the bar,
 * above windows, so the screen's corners look rounded like the bar flows
 * into them; it takes no clicks. Disabled in translucent/glass bar mode so
 * dark corner wedges don't cut into the wallpaper under the glass bar.
 */
pub fn view(_monitor: &Monitor) -> LayerWindow {
    let settings = Settings::read();
    let glass_bar = settings.flag("bar_transparent") && !settings.flag("reduce_transparency");
    drop(settings);

    if glass_bar {
        return LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .layer(Layer::Top)
            .space(Zone::Respect)
            .namespace("screen-mask")
            .click_through()
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent).fill(Color::TRANSPARENT));
    }

    let theme = theme::current();

    let hole = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .radius(SCREEN_RADIUS)
        .fill(Mask);

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Top)
        .space(Zone::Respect)
        .namespace("screen-mask")
        .click_through()
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme.background)
                .opacity(Curtain::read().items.value())
                .child(hole),
        )
}
