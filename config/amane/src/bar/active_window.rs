use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;

use amane::Service;

// tracks the focused Hyprland window's app name, matching lickintosh's ActiveWindow.qml
pub struct ActiveWindow {
    app_name: String,
    fallback: String,
}

impl Service for ActiveWindow {
    fn new() -> Self {
        let fallback = read_os_name();
        let app_name = read_active_hypr_app(&fallback);

        Self { app_name, fallback }
    }

    // event-driven via Hyprland's IPC socket2; exits cleanly on other compositors
    fn listen() {
        let Some(socket_path) = hypr_socket2_path() else {
            return;
        };

        let Ok(stream) = UnixStream::connect(socket_path) else {
            return;
        };

        let reader = BufReader::new(stream);

        for line in reader.lines() {
            let Ok(line) = line else {
                break;
            };

            if let Some(payload) = line.strip_prefix("activewindow>>") {
                let (class, title) = payload.split_once(',').unwrap_or((payload, ""));
                let (fallback, current) = {
                    let state = Self::read();
                    (state.fallback.clone(), state.app_name.clone())
                };
                let next = format_name(class.trim(), title.trim(), &fallback);

                if next != current {
                    Self::write().app_name = next;
                }
            } else if line.starts_with("activewindowv2>>")
                || line.starts_with("closewindow>>")
                || line.starts_with("openwindow>>")
                || line.starts_with("movewindow>>")
                || line.starts_with("workspace>>")
                || line.starts_with("workspacev2>>")
                || line.starts_with("activespecial>>")
                || line.starts_with("activespecialv2>>")
                || line.starts_with("focusedmon>>")
            {
                let (fallback, current) = {
                    let state = Self::read();
                    (state.fallback.clone(), state.app_name.clone())
                };
                let next = read_active_hypr_app(&fallback);

                if next != current {
                    Self::write().app_name = next;
                }
            }
        }
    }
}

impl ActiveWindow {
    pub fn name(&self) -> &str {
        &self.app_name
    }
}

fn hypr_socket2_path() -> Option<String> {
    let runtime = env::var("XDG_RUNTIME_DIR").ok()?;
    let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;

    if runtime.is_empty() || signature.is_empty() {
        return None;
    }

    Some(format!("{runtime}/hypr/{signature}/.socket2.sock"))
}

fn read_os_name() -> String {
    let Ok(text) = fs::read_to_string("/etc/os-release") else {
        return String::from("Linux");
    };

    let mut pretty = None;

    for line in text.lines() {
        if let Some(value) = line.strip_prefix("NAME=") {
            let clean = value.trim().trim_matches('"').trim_matches('\'');
            if !clean.is_empty() {
                return String::from(clean);
            }
        } else if let Some(value) = line.strip_prefix("PRETTY_NAME=") {
            let clean = value.trim().trim_matches('"').trim_matches('\'');
            if !clean.is_empty() {
                pretty = Some(String::from(clean));
            }
        }
    }

    pretty.unwrap_or_else(|| String::from("Linux"))
}

fn read_active_hypr_app(fallback: &str) -> String {
    let json = amane::output("hyprctl activewindow -j");

    if json.trim().is_empty() || json.trim() == "{}" {
        return String::from(fallback);
    }

    let class = json_string(&json, "class").unwrap_or_default();
    let title = json_string(&json, "title").unwrap_or_default();

    format_name(&class, &title, fallback)
}

// mirrors lickintosh ActiveWindow.qml's formatName/findCommonWord heuristic
fn format_name(win_class: &str, win_title: &str, fallback: &str) -> String {
    if win_class.is_empty() && win_title.is_empty() {
        return String::from(fallback);
    }

    if let Some(common) = find_common_word(win_class, win_title) {
        return capitalize(&common);
    }

    let candidate = if !win_class.is_empty() {
        // drop reverse-DNS prefixes like "org.mozilla.firefox" -> "firefox"
        win_class
            .rsplit('.')
            .next()
            .unwrap_or(win_class)
            .replace('-', " ")
    } else {
        win_title
            .split(['-', '·', '—', '–'])
            .last()
            .unwrap_or(win_title)
            .trim()
            .to_string()
    };

    if candidate.is_empty() {
        String::from(fallback)
    } else {
        capitalize(&candidate)
    }
}

fn find_common_word(class_str: &str, title_str: &str) -> Option<String> {
    if class_str.is_empty() || title_str.is_empty() {
        return None;
    }

    let split_words = |text: &str| -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| c.is_whitespace() || matches!(c, '_' | '.' | '-'))
            .filter(|w| w.len() > 1)
            .map(String::from)
            .collect()
    };

    let class_words = split_words(class_str);
    let title_words = split_words(title_str);

    class_words.into_iter().find(|w| title_words.contains(w))
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };

    let mut out = String::new();
    out.extend(first.to_uppercase());
    out.push_str(chars.as_str());
    out
}

// minimal top-level JSON string field extractor (no serde in amane configs)
fn json_string(json: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{key}\"");
    let start = json.find(&pattern)?;
    let rest = &json[start + pattern.len()..];
    let colon = rest.find(':')?;
    let mut chars = rest[colon + 1..].chars().skip_while(|c| c.is_whitespace());

    if chars.next()? != '"' {
        return None;
    }

    let mut out = String::new();
    let mut escaped = false;

    for ch in chars {
        if escaped {
            out.push(match ch {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '"' => '"',
                '\\' => '\\',
                '/' => '/',
                other => other,
            });
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }

    None
}
