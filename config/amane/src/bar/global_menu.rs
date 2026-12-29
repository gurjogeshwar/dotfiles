use std::cell::Cell;

use amane::{Center, Color, Padding, Pointer, Rectangle, Row, Text, Weight, Widget};

use crate::bar::pill;
use crate::fonts;
use crate::overlay::{Overlay, utility::Page};
use crate::settings;
use crate::theme::Theme;

thread_local! {
    static HOVERED: Cell<Option<&'static str>> = const { Cell::new(None) };
}

// Authentic macOS menu bar strip: crisp white SF Pro Text with subtle hover pills
pub fn view(theme: &Theme) -> Row {
    let text_color = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 230)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 232)
    };
    let hover_bg = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 22)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 30)
    };

    let item = |label: &'static str, action: fn()| -> Rectangle {
        let width = pill::text_width(label, 12.5) + 12.0;
        let is_hovered = HOVERED.get() == Some(label);
        Rectangle::new()
            .width(width)
            .height(22.0)
            .radius(5.0)
            .fill(if is_hovered { hover_bg } else { Color::TRANSPARENT })
            .padding(Padding {
                top: 0.0,
                right: 6.0,
                bottom: 0.0,
                left: 6.0,
            })
            .cursor(Pointer)
            .on_hover(move |inside| {
                if inside {
                    HOVERED.set(Some(label));
                } else if HOVERED.get() == Some(label) {
                    HOVERED.set(None);
                }
            })
            .on_click(move |_| action())
            .align_child(Center, Center)
            .child(
                Text::new(label)
                    .size(12.5)
                    .font(fonts::BODY)
                    .weight(Weight::Medium)
                    .color(text_color),
            )
    };

    let items: Vec<Box<dyn Widget>> = vec![
        Box::new(item("File", || amane::spawn("maia"))),
        Box::new(item("Edit", || amane::spawn("vicinae vicinae://launch/clipboard/history"))),
        Box::new(item("View", || Overlay::toggle_utility_page(Page::Notifications))),
        Box::new(item("Window", || {
            let _ = crate::switcher::ipc(&[String::from("toggle")]);
        })),
        Box::new(item("Settings", settings::open)),
    ];

    Row::new(items).gap(2.0).align(Center)
}
