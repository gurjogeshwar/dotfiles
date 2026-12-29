use std::env;

#[derive(Clone, Debug, PartialEq)]
pub struct HyprClient {
    pub address: String,
    pub class: String,
    pub title: String,
    pub workspace_id: i64,
    pub workspace_name: String,
    pub is_special: bool,
    pub focus_history_id: i64,
    pub mapped: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HyprMonitor {
    pub name: String,
    pub description: String,
    pub width: i64,
    pub height: i64,
    pub refresh: f32,
    pub x: i64,
    pub y: i64,
    pub scale: f32,
    pub focused: bool,
    pub available_modes: Vec<String>,
}

pub fn socket2_path() -> Option<String> {
    let runtime = env::var("XDG_RUNTIME_DIR").ok()?;
    let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;

    if runtime.is_empty() || signature.is_empty() {
        return None;
    }

    Some(format!("{runtime}/hypr/{signature}/.socket2.sock"))
}

pub fn clients() -> Vec<HyprClient> {
    let raw = amane::output("hyprctl clients -j");
    let mut out = Vec::new();

    for obj in split_objects(&raw) {
        let mapped = json_bool(&obj, "mapped").unwrap_or(true);
        if !mapped {
            continue;
        }

        let address = json_string(&obj, "address").unwrap_or_default();
        if address.is_empty() {
            continue;
        }

        let class = json_string(&obj, "class").unwrap_or_default();
        let title = json_string(&obj, "title").unwrap_or_default();
        if class.is_empty() && title.is_empty() {
            continue;
        }

        let workspace_id = json_nested_i64(&obj, "workspace", "id").unwrap_or(0);
        let workspace_name = json_nested_string(&obj, "workspace", "name").unwrap_or_default();
        let ws_type = json_nested_string(&obj, "workspace", "type").unwrap_or_default();
        let is_special = ws_type == "special" || workspace_name.starts_with("special:");
        let focus_history_id = json_i64(&obj, "focusHistoryID").unwrap_or(999);

        out.push(HyprClient {
            address,
            class,
            title,
            workspace_id,
            workspace_name,
            is_special,
            focus_history_id,
            mapped,
        });
    }

    out.sort_by_key(|c| c.focus_history_id);
    out
}

pub fn monitors() -> Vec<HyprMonitor> {
    let raw = amane::output("hyprctl monitors -j");
    let mut out = Vec::new();

    for obj in split_objects(&raw) {
        let Some(name) = json_string(&obj, "name") else {
            continue;
        };
        if name.is_empty() {
            continue;
        }

        let description = json_string(&obj, "description").unwrap_or_default();
        let width = json_i64(&obj, "width").unwrap_or(1920);
        let height = json_i64(&obj, "height").unwrap_or(1080);
        let refresh = json_f32(&obj, "refreshRate").unwrap_or(60.0);
        let x = json_i64(&obj, "x").unwrap_or(0);
        let y = json_i64(&obj, "y").unwrap_or(0);
        let scale = json_f32(&obj, "scale").unwrap_or(1.0);
        let focused = json_bool(&obj, "focused").unwrap_or(false);
        let available_modes = json_string_array(&obj, "availableModes");

        out.push(HyprMonitor {
            name,
            description,
            width,
            height,
            refresh,
            x,
            y,
            scale,
            focused,
            available_modes,
        });
    }

    out
}

pub fn open_special_workspace() -> Option<String> {
    let raw = amane::output("hyprctl monitors -j");
    for obj in split_objects(&raw) {
        if !json_bool(&obj, "focused").unwrap_or(false) {
            continue;
        }
        let name = json_nested_string(&obj, "specialWorkspace", "name")?;
        if !name.is_empty() {
            return Some(name);
        }
    }
    None
}

pub fn focus_workspace(index: i64) {
    eval(&format!(
        "local sp = hl.get_active_special_workspace(); if sp and sp.name and sp.name ~= \"\" then hl.dispatch(hl.dsp.workspace.toggle_special((sp.name:gsub(\"^special:\", \"\")))) end; hl.dispatch(hl.dsp.focus({{ workspace = {index} }}))"
    ));
}

pub fn focus_window(address: &str) {
    let escaped = address.replace(['\'', '"'], "");
    eval(&format!(
        "local target = hl.get_window(\"address:{escaped}\"); local sp = hl.get_active_special_workspace(); local tws = target and target.workspace; local is_sp = tws and tws.name and tws.name:match(\"^special:\") ~= nil; if is_sp then local bare = tws.name:gsub(\"^special:\", \"\"); if not (sp and sp.name == tws.name) then hl.dispatch(hl.dsp.workspace.toggle_special(bare)) end else if sp and sp.name and sp.name ~= \"\" then hl.dispatch(hl.dsp.workspace.toggle_special((sp.name:gsub(\"^special:\", \"\")))) end; if tws and tws.id and tws.id > 0 then hl.dispatch(hl.dsp.focus({{ workspace = tws.id }})) end end; hl.dispatch(hl.dsp.focus({{ window = \"address:{escaped}\" }}))"
    ));
}

pub fn close_window(address: &str) {
    let escaped = address.replace(['\'', '"'], "");
    amane::spawn(&format!(
        "hyprctl dispatch 'hl.dsp.window.close({{ window = \"address:{escaped}\" }})'"
    ));
}

pub fn eval(lua: &str) {
    let escaped = lua.replace('\'', "'\\''");
    amane::spawn(&format!("hyprctl eval '{escaped}'"));
}

pub fn set_monitor(name: &str, mode: &str, pos: &str, scale: f32) {
    eval(&format!(
        "hl.monitor({{ output = \"{name}\", mode = \"{mode}\", position = \"{pos}\", scale = {scale:.2} }})"
    ));
}

// splits a JSON array of objects at brace depth 1 (handles strings & escapes)
pub fn split_objects(json: &str) -> Vec<String> {
    let mut objects = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = None;

    for (idx, ch) in json.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            '{' => {
                if depth == 0 {
                    start = Some(idx);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0
                    && let Some(s) = start.take()
                {
                    objects.push(json[s..=idx].to_string());
                }
            }
            _ => {}
        }
    }

    objects
}

pub fn json_string(json: &str, key: &str) -> Option<String> {
    let rest = after_colon(json, key)?;
    let mut chars = rest.chars().skip_while(|c| c.is_whitespace());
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

pub fn json_i64(json: &str, key: &str) -> Option<i64> {
    let rest = after_colon(json, key)?;
    let token: String = rest
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    token.parse().ok()
}

pub fn json_f32(json: &str, key: &str) -> Option<f32> {
    let rest = after_colon(json, key)?;
    let token: String = rest
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.')
        .collect();
    token.parse().ok()
}

pub fn json_bool(json: &str, key: &str) -> Option<bool> {
    let rest = after_colon(json, key)?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub fn json_nested_i64(json: &str, parent_key: &str, child_key: &str) -> Option<i64> {
    let rest = after_colon(json, parent_key)?.trim_start();
    if !rest.starts_with('{') {
        return None;
    }
    let end = rest.find('}')?;
    json_i64(&rest[..=end], child_key)
}

pub fn json_nested_string(json: &str, parent_key: &str, child_key: &str) -> Option<String> {
    let rest = after_colon(json, parent_key)?.trim_start();
    if !rest.starts_with('{') {
        return None;
    }
    let end = rest.find('}')?;
    json_string(&rest[..=end], child_key)
}

pub fn json_string_array(json: &str, key: &str) -> Vec<String> {
    let Some(rest) = after_colon(json, key) else {
        return Vec::new();
    };
    let rest = rest.trim_start();
    if !rest.starts_with('[') {
        return Vec::new();
    }
    let Some(end) = rest.find(']') else {
        return Vec::new();
    };
    let inner = &rest[1..end];
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if !in_str {
            if ch == '"' {
                in_str = true;
                cur.clear();
            }
        } else if escaped {
            cur.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            in_str = false;
            out.push(cur.clone());
        } else {
            cur.push(ch);
        }
    }
    out
}

fn after_colon<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let pattern = format!("\"{key}\"");
    let mut offset = 0;
    while let Some(pos) = json[offset..].find(&pattern) {
        let idx = offset + pos + pattern.len();
        let after = json[idx..].trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            return Some(rest);
        }
        offset = idx;
    }
    None
}
