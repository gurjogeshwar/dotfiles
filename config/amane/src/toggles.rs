use std::process::{Child, Command};
use std::sync::Mutex;

use amane::Service;

use crate::hypr;
use crate::osd::{self, OsdKind};

static INHIBIT_CHILD: Mutex<Option<Child>> = Mutex::new(None);
static SUNSET_CHILD: Mutex<Option<Child>> = Mutex::new(None);

pub struct Toggles {
    pub game_mode: bool,
    pub keep_awake: bool,
    pub night_shift: bool,
}

impl Service for Toggles {
    fn new() -> Self {
        Self {
            game_mode: false,
            keep_awake: false,
            night_shift: false,
        }
    }

    fn listen() {}
}

pub fn toggle_game_mode() {
    let next = {
        let mut t = Toggles::write();
        t.game_mode = !t.game_mode;
        t.game_mode
    };

    if next {
        hypr::eval(
            "hl.config({ animations = { enabled = false }, decoration = { rounding = 0, shadow = { enabled = false }, blur = { enabled = false } }, general = { gaps_in = 0, gaps_out = 0, border_size = 1 } })",
        );
        osd::show(OsdKind::Message {
            icon: "󰊗",
            text: String::from("Game Mode ON"),
        });
    } else {
        amane::spawn("hyprctl reload");
        osd::show(OsdKind::Message {
            icon: "󰊗",
            text: String::from("Game Mode OFF"),
        });
    }
}

pub fn toggle_keep_awake() {
    let next = {
        let mut t = Toggles::write();
        t.keep_awake = !t.keep_awake;
        t.keep_awake
    };

    if let Ok(mut guard) = INHIBIT_CHILD.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if next {
            if let Ok(child) = Command::new("systemd-inhibit")
                .args([
                    "--what=idle:sleep",
                    "--who=amane",
                    "--why=Keep Awake",
                    "sleep",
                    "infinity",
                ])
                .spawn()
            {
                *guard = Some(child);
            }
        }
    }

    osd::show(OsdKind::Message {
        icon: if next { "󰅶" } else { "󰾪" },
        text: String::from(if next {
            "Keep Awake ON"
        } else {
            "Keep Awake OFF"
        }),
    });
}

pub fn toggle_night_shift() {
    let next = {
        let mut t = Toggles::write();
        t.night_shift = !t.night_shift;
        t.night_shift
    };

    if let Ok(mut guard) = SUNSET_CHILD.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if next {
            if let Ok(child) = Command::new("hyprsunset").args(["-t", "4000"]).spawn() {
                *guard = Some(child);
            }
        }
    }

    osd::show(OsdKind::Message {
        icon: if next { "󰖔" } else { "󰖨" },
        text: String::from(if next {
            "Night Shift ON (4000K)"
        } else {
            "Night Shift OFF"
        }),
    });
}

pub fn ipc(arguments: &[String]) -> String {
    let what = arguments.first().map(String::as_str).unwrap_or("");
    match what {
        "gamemode" | "game" => toggle_game_mode(),
        "awake" | "caffeine" | "keep-awake" => toggle_keep_awake(),
        "night" | "nightshift" | "night-shift" => toggle_night_shift(),
        _ => return String::from("usage: toggle gamemode|awake|nightshift"),
    }
    String::from("ok")
}
