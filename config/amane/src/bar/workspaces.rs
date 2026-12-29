use amane::{
    Center, Color, Full, Monitor, Parent, Pointer, Rectangle, Row, Service, Stack, Start, Text,
    Weight, Widget, Workspace, Workspaces,
};

use super::active_window::ActiveWindow;
use super::global_menu;
use super::{motion, star};
use crate::fonts;
use crate::overlay::Overlay;
use crate::settings::Settings;
use crate::theme::Theme;

// Apple menu logo and inactive dot; active star is drawn in star.rs
const LOGO: &str = "\u{f179}";
const INACTIVE: &str = "\u{f444}";

// compact macOS-friendly workspace strip
const SLOT: f32 = 20.0;
const SLOT_GAP: f32 = 2.0;
const STRIP_HEIGHT: f32 = 22.0;
const STRIP_PADDING: f32 = 2.0;

// tight macOS left edge margin
const EDGE: f32 = 10.0;

pub fn view(monitor: &Monitor, theme: &Theme, width: f32) -> Row {
    let workspaces = Workspaces::read();

    let mut own: Vec<&Workspace> = Vec::new();

    for workspace in workspaces.list() {
        if workspace.output() == Some(monitor.name.as_str()) {
            own.push(workspace);
        }
    }

    own.sort_by_key(|workspace| workspace.index());

    let settings = Settings::read();

    let show_logo = settings.flag("bar_logo");
    let show_active_window = settings.flag("bar_active_window");
    let show_global_menu = settings.flag("bar_global_menu");
    let show_workspaces = settings.flag("bar_workspaces");
    let show_workspace_name = settings.flag("bar_workspace_name");
    let style = settings.text("workspace_style").to_string();

    drop(settings);

    let mut items: Vec<Box<dyn Widget>> = vec![Box::new(Rectangle::new().width(EDGE).height(1.0))];

    if show_logo {
        let logo = Rectangle::new()
            .width(22.0)
            .height(STRIP_HEIGHT)
            .cursor(Pointer)
            .on_click(|_| Overlay::toggle_power_menu())
            .align_child(Center, Center)
            .child(Text::new(LOGO).size(15.0).font(fonts::NERD).color(Color::WHITE));

        items.push(Box::new(logo));
    }

    if show_active_window {
        let app_name = ActiveWindow::read().name().to_string();

        let label = Text::new(app_name)
            .size(13.0)
            .font(fonts::BODY)
            .weight(Weight::Bold)
            .color(Color::WHITE);

        items.push(Box::new(label));
    }

    if show_global_menu {
        items.push(Box::new(global_menu::view(theme)));
    }

    if show_workspaces && !own.is_empty() {
        items.push(Box::new(strip(monitor, &own, theme, &style)));
    }

    if show_workspace_name {
        let name = Text::new(active_name(&own))
            .size(12.5)
            .font(fonts::BODY)
            .weight(Weight::Medium)
            .color(theme.secondary_text);

        items.push(Box::new(name));
    }

    Row::new(items)
        .width(width)
        .height(Parent)
        .gap(8.0)
        .justify(Start)
        .align(Center)
}

// dots or numbers inside a compact translucent capsule with a sliding accent highlight
fn strip(monitor: &Monitor, workspaces: &[&Workspace], theme: &Theme, style: &str) -> Rectangle {
    let mut slots: Vec<Box<dyn Widget>> = Vec::new();
    let mut active = 0;

    for (position, workspace) in workspaces.iter().enumerate() {
        if workspace.active() {
            active = position;
        }

        slots.push(Box::new(slot(workspace, theme, style)));
    }

    let count = workspaces.len() as f32;
    let gaps = (count - 1.0).max(0.0);
    let content = count * SLOT + gaps * SLOT_GAP;

    let (offset, rotation) = motion::highlight(&monitor.name, active, SLOT + SLOT_GAP);

    let active_fill = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 46)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 66)
    };
    let active_fg = if theme.light {
        Color::rgb(0x11, 0x11, 0x11)
    } else {
        Color::WHITE
    };

    let highlight = Rectangle::new()
        .width(SLOT)
        .height(SLOT)
        .radius(Full)
        .fill(active_fill)
        .translate(offset, 0.0);

    let active_index = workspaces.get(active).map_or(1, |workspace| workspace.index() as usize);

    let highlight: Box<dyn Widget> = match style {
        "numbers" => Box::new(
            highlight
                .align_child(Center, Center)
                .child(number(active_index, active_fg)),
        ),
        "dots" => Box::new(highlight),
        _ => Box::new(highlight.child(star::view(SLOT, rotation, active_fg))),
    };

    let layers = Stack::new(vec![Box::new(Row::new(slots).gap(SLOT_GAP).align(Center)), highlight]);

    let strip_bg = if theme.light {
        Color::rgba(0x00, 0x00, 0x00, 18)
    } else {
        Color::rgba(0xff, 0xff, 0xff, 26)
    };

    Rectangle::new()
        .width(content + STRIP_PADDING * 2.0)
        .height(STRIP_HEIGHT)
        .radius(Full)
        .fill(strip_bg)
        .align_child(Center, Center)
        .child(layers)
}

fn slot(workspace: &Workspace, theme: &Theme, style: &str) -> Rectangle {
    let index = workspace.index() as i64;

    let color = if workspace.urgent() {
        theme.danger
    } else if workspace.active() {
        Color::TRANSPARENT
    } else {
        theme.muted_text
    };

    let mark = if style == "numbers" {
        number(workspace.index() as usize, color)
    } else {
        Text::new(INACTIVE).size(9.5).font(fonts::SYMBOLS).color(color)
    };

    Rectangle::new()
        .width(SLOT)
        .height(SLOT)
        .cursor(Pointer)
        .on_click(move |_| crate::hypr::focus_workspace(index))
        .align_child(Center, Center)
        .child(mark)
}

fn number(index: usize, color: Color) -> Text {
    Text::new(index.to_string())
        .size(11.0)
        .font(fonts::BODY)
        .weight(Weight::Bold)
        .tight()
        .color(color)
}

fn active_name(workspaces: &[&Workspace]) -> String {
    for workspace in workspaces {
        if !workspace.active() {
            continue;
        }

        let index = workspace.index().to_string();

        return match workspace.name() {
            Some(name) if !name.is_empty() && name != index => String::from(name),
            _ => format!("Workspace {index}"),
        };
    }

    String::from("Desktop")
}
