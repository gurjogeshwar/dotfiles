mod app_icon;
mod bar;
mod clock;
mod converter;
mod desktop_icons;
mod devices;
mod dock;
mod floating;
mod fonts;
mod glass;
mod hypr;
mod integrations;
mod liquid;
mod lock_screen;
mod mixer;
mod motion;
mod osd;
mod overlay;
mod pomodoro;
mod profile;
mod recorder;
mod screen_mask;
mod settings;
mod switcher;
mod theme;
mod timers;
mod toggles;
mod tray;
mod tray_menu;
mod wallpaper;

use amane::{App, Apps, Notifications, Service};

use desktop_icons::DesktopIcons;
use devices::Devices;
use dock::Dock;
use integrations::Export;
use lock_screen::Logind;
use osd::Osd;
use timers::Timers;
use tray::Tray;
use wallpaper::{Shuffle, Wallpaper};

fn main() {
    // reading it once starts the palette before the first frame
    drop(Wallpaper::read());

    // counts down to the next random wallpaper while shuffle is on
    drop(Shuffle::read());

    // the app list is read once up front, so the launcher opens without waiting for it
    drop(Apps::read());

    // the notification server starts here, so nothing sent before the panel first opens is lost
    drop(Notifications::read());

    // listens for logind asking to lock, like `loginctl lock-session` from the power menu
    drop(Logind::read());

    // notifies when a usb device like a mouse or keyboard is plugged in or pulled out
    drop(Devices::read());

    // tracks open Hyprland windows for the dock
    drop(Dock::read());

    // watches audio, brightness, battery, and bluetooth for the glass OSD
    drop(Osd::read());

    // runs stopwatch, countdown timer, and alarm background ticks
    drop(Timers::read());

    // watches ~/Desktop when desktop icons are enabled
    drop(DesktopIcons::read());

    // watches StatusNotifierWatcher for tray items
    drop(Tray::read());

    // reads keyboard backlight and audio output sinks for the notch panel
    drop(overlay::control_center::hardware::NotchHardware::read());

    // writes the theme out to the programs turned on under integrations
    drop(Export::read());

    App::new()
        .font(fonts::BODY)
        .window_per_monitor(wallpaper::view)
        // over the wallpaper, under everything else
        .window_per_monitor(desktop_icons::view)
        .window_per_monitor(floating::view)
        // made before the bar and panels, so it sits under them in the same layer
        .window_per_monitor(screen_mask::view)
        .window_per_monitor(bar::view)
        .window_per_monitor(dock::view)
        // under the panels, catching clicks outside them when that setting is on
        .window_per_monitor(overlay::dismiss::view)
        .window_per_monitor(overlay::view)
        .window_per_monitor(overlay::control_center::view)
        .window_per_monitor(tray_menu::view)
        .window_per_monitor(osd::view)
        .window_per_monitor(switcher::view)
        .window_per_monitor(wallpaper::picker::view)
        .lock(lock_screen::view)
        .ipc("launcher", overlay::launcher::ipc)
        .ipc("utility", overlay::utility::ipc)
        .ipc("control", overlay::control_center::ipc)
        .ipc("settings", settings::ipc)
        .ipc("lock", lock_screen::ipc)
        .ipc("wallpaper", wallpaper::picker::ipc)
        .ipc("converter", converter::ipc)
        .ipc("mixer", mixer::ipc)
        .ipc("record", recorder::ipc)
        .ipc("dock", dock::ipc)
        .ipc("switcher", switcher::ipc)
        .ipc("osd", osd::ipc)
        .ipc("toggle", toggles::ipc)
        .ipc("timer", timers::ipc)
        .run();
}
