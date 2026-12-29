use super::super::choice;
use super::super::page::Page;
use super::super::slider::{self, Range};
use super::super::switch;

pub fn build(page: &mut Page) {
    choice::add(
        page,
        "bar_position",
        "Position",
        "Place the status bar on the top or bottom edge",
        &[("Top", "top"), ("Bottom", "bottom")],
    );

    slider::add(
        page,
        "bar_height",
        "Height",
        "Adjust status bar height without changing its content scale",
        Range {
            min: 28.0,
            max: 64.0,
            step: 2.0,
            label: slider::pixels,
        },
    );

    switch::add(
        page,
        "bar_transparent",
        "Liquid glass bar",
        "Float a macOS-style frosted bar with compositor blur, soft liquid reflections and a bright edge",
    );

    switch::add(
        page,
        "bar_auto_hide",
        "Auto-hide",
        "Collapse to a thin screen-edge trigger when the pointer leaves",
    );

    choice::add(
        page,
        "workspace_style",
        "Workspace indicator",
        "Choose the workspace strip presentation",
        &[("Pill", "pill"), ("Dots", "dots"), ("Numbers", "numbers")],
    );

    page.end_group();

    switch::add(page, "bar_logo", "Menu logo", "Show the power-menu launcher");
    switch::add(
        page,
        "bar_active_window",
        "Active application",
        "Show the focused Hyprland window's app name",
    );
    switch::add(
        page,
        "bar_global_menu",
        "Menu bar actions",
        "Show compact File/Edit/View/Window/Settings strip beside the app name",
    );
    switch::add(page, "bar_workspaces", "Workspaces", "Show the workspace indicator");
    switch::add(page, "bar_workspace_name", "Workspace name", "Show the active workspace label");
    switch::add(
        page,
        "bar_notch",
        "Dynamic notch",
        "Show the centered lickintosh notch for media, timer, and recording",
    );

    page.end_group();

    switch::add(page, "bar_audio", "Volume", "Show output volume icon and percentage");
    switch::add(page, "bar_media", "Media (classic mode)", "Show media pill when notch is off");
    switch::add(page, "bar_battery", "Battery", "Show battery status");
    switch::add(page, "bar_memory", "Memory", "Show memory usage ring");
    switch::add(page, "bar_bluetooth", "Bluetooth", "Show Bluetooth quick toggle icon");
    switch::add(page, "bar_wifi", "Wi-Fi", "Show live Wi-Fi / network signal icon");
    switch::add(page, "bar_control_center", "Control Center", "Show Control Center button");
    switch::add(page, "bar_clock", "Clock and date", "Show time and date in the bar");
    switch::add(
        page,
        "bar_notif_badge",
        "Notification badge",
        "Show unread notification count pill next to the clock",
    );
    switch::add(
        page,
        "bar_tray",
        "Legacy notifications button",
        "Fallback button when notch or clock is disabled",
    );

    page.end_group();

    switch::add(page, "clock_24_hour", "24-hour clock", "Use 24-hour time instead of AM/PM");
    switch::add(page, "clock_seconds", "Show seconds", "Include seconds in the status-bar clock");

    page.end_group();

    switch::add(page, "dock_enabled", "Bottom dock", "Show the floating macOS-style dock");
    switch::add(page, "dock_auto_hide", "Dock auto-hide", "Hide the dock until hovering the bottom edge");
    slider::add(
        page,
        "dock_size",
        "Dock icon size",
        "Base icon size for the bottom dock",
        Range {
            min: 32.0,
            max: 68.0,
            step: 2.0,
            label: slider::pixels,
        },
    );
    switch::add(page, "osd_enabled", "On-screen display", "Show glass volume, brightness, battery, and Bluetooth OSDs");
    switch::add(page, "desktop_icons_enabled", "Desktop icons", "Show files from ~/Desktop on the desktop layer");
    choice::add(
        page,
        "lock_clock_style",
        "Lock clock style",
        "Choose the lock-screen clock typography",
        &[("Classic", "classic"), ("Bold", "bold"), ("Compact", "compact")],
    );

    page.end_group();
}
