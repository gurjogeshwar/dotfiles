use std::thread;
use std::time::{Duration, Instant};

use amane::Service;

use crate::clock::Clock;
use crate::osd::{self, OsdKind};

pub struct Timers {
    pub stopwatch_running: bool,
    pub stopwatch_started: Option<Instant>,
    pub stopwatch_elapsed: Duration,

    pub countdown_running: bool,
    pub countdown_end: Option<Instant>,
    pub countdown_left: Duration,

    // HH:MM alarm string
    pub alarm: Option<String>,
    pub alarm_last_fired: String,
}

impl Service for Timers {
    fn new() -> Self {
        Self {
            stopwatch_running: false,
            stopwatch_started: None,
            stopwatch_elapsed: Duration::ZERO,
            countdown_running: false,
            countdown_end: None,
            countdown_left: Duration::ZERO,
            alarm: None,
            alarm_last_fired: String::new(),
        }
    }

    fn listen() {
        loop {
            thread::sleep(Duration::from_millis(500));

            let mut fire_countdown = false;
            let mut fire_alarm = None;

            {
                let mut t = Timers::write();
                if t.countdown_running
                    && let Some(end) = t.countdown_end
                {
                    let now = Instant::now();
                    if now >= end {
                        t.countdown_running = false;
                        t.countdown_end = None;
                        t.countdown_left = Duration::ZERO;
                        fire_countdown = true;
                    } else {
                        t.countdown_left = end.duration_since(now);
                    }
                }

                if let Some(target) = t.alarm.clone() {
                    let now_hm = Clock::read().time(false);
                    let short = now_hm.split_whitespace().next().unwrap_or(&now_hm);
                    if short == target && t.alarm_last_fired != target {
                        t.alarm_last_fired = target.clone();
                        t.alarm = None;
                        fire_alarm = Some(target);
                    }
                }
            }

            if fire_countdown {
                amane::spawn("notify-send 'Timer' 'Countdown finished'");
                osd::show(OsdKind::Message {
                    icon: "󰔛",
                    text: String::from("Timer finished"),
                });
            }

            if let Some(hm) = fire_alarm {
                amane::spawn(&format!("notify-send 'Alarm' '{hm}'"));
                osd::show(OsdKind::Message {
                    icon: "󰀠",
                    text: format!("Alarm {hm}"),
                });
            }
        }
    }
}

pub fn stopwatch_status() -> Option<String> {
    let t = Timers::read();
    if !t.stopwatch_running && t.stopwatch_elapsed.is_zero() {
        return None;
    }
    let total = t.stopwatch_elapsed
        + t.stopwatch_started
            .map(|s| s.elapsed())
            .unwrap_or(Duration::ZERO);
    Some(fmt_duration(total))
}

pub fn countdown_status() -> Option<String> {
    let t = Timers::read();
    if !t.countdown_running && t.countdown_left.is_zero() {
        return None;
    }
    Some(fmt_duration(t.countdown_left))
}

pub fn alarm_status() -> Option<String> {
    Timers::read().alarm.clone()
}

pub fn toggle_stopwatch() {
    let mut t = Timers::write();
    if t.stopwatch_running {
        if let Some(s) = t.stopwatch_started.take() {
            t.stopwatch_elapsed += s.elapsed();
        }
        t.stopwatch_running = false;
    } else {
        t.stopwatch_started = Some(Instant::now());
        t.stopwatch_running = true;
    }
}

pub fn reset_stopwatch() {
    let mut t = Timers::write();
    t.stopwatch_running = false;
    t.stopwatch_started = None;
    t.stopwatch_elapsed = Duration::ZERO;
}

pub fn start_countdown(seconds: u64) {
    let mut t = Timers::write();
    let d = Duration::from_secs(seconds.max(1));
    t.countdown_running = true;
    t.countdown_left = d;
    t.countdown_end = Some(Instant::now() + d);
}

pub fn clear_countdown() {
    let mut t = Timers::write();
    t.countdown_running = false;
    t.countdown_end = None;
    t.countdown_left = Duration::ZERO;
}

pub fn set_alarm(hhmm: &str) {
    let mut t = Timers::write();
    if hhmm.is_empty() || hhmm == "off" || hhmm == "clear" {
        t.alarm = None;
    } else {
        t.alarm = Some(hhmm.to_string());
    }
}

fn fmt_duration(d: Duration) -> String {
    let secs = d.as_secs();
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

pub fn ipc(arguments: &[String]) -> String {
    let cmd = arguments.first().map(String::as_str).unwrap_or("stopwatch");
    match cmd {
        "stopwatch" => {
            if arguments.get(1).map(String::as_str) == Some("reset") {
                reset_stopwatch();
            } else {
                toggle_stopwatch();
            }
        }
        "countdown" | "timer" => {
            if let Some(arg) = arguments.get(1) {
                if arg == "clear" || arg == "stop" {
                    clear_countdown();
                } else if let Ok(secs) = arg.parse::<u64>() {
                    start_countdown(secs);
                }
            }
        }
        "alarm" => {
            if let Some(arg) = arguments.get(1) {
                set_alarm(arg);
            } else {
                set_alarm("off");
            }
        }
        "clear" => {
            reset_stopwatch();
            clear_countdown();
            set_alarm("off");
        }
        _ => return String::from("usage: timer stopwatch [reset]|countdown <sec|clear>|alarm <HH:MM|off>"),
    }
    String::from("ok")
}
