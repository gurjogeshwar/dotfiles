use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use amane::{Argument, Bus, Service, Value};

const MAX_PIXMAP_DIM: u32 = 512;
const TARGET_ICON_SIZE: i64 = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct TrayItem {
    pub service: String,
    pub label: String,
    pub icon_path: Option<PathBuf>,
    pub icon_glyph: &'static str,
    pub menu_path: Option<String>,
    pub item_is_menu: bool,
    pub has_activate: bool,
    pub has_context_menu: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenuEntry {
    Item {
        id: i32,
        label: String,
        enabled: bool,
        has_submenu: bool,
    },
    Separator,
}

pub struct Tray {
    pub items: Vec<TrayItem>,
}

impl Service for Tray {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    // Watches org.kde.StatusNotifierWatcher (RegisteredStatusNotifierItems) via gdbus
    fn listen() {
        // Pick up items that registered before amane started.
        refresh();

        let Ok(mut child) = Command::new("gdbus")
            .args([
                "monitor",
                "--session",
                "--dest",
                "org.kde.StatusNotifierWatcher",
                "--object-path",
                "/StatusNotifierWatcher",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };

        let Some(stdout) = child.stdout.take() else {
            return;
        };

        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else {
                break;
            };
            if line.contains("StatusNotifierItemRegistered")
                || line.contains("StatusNotifierItemUnregistered")
            {
                refresh();
            }
        }
    }
}

pub fn refresh() {
    let bus = Bus::session();
    let registered = bus.property(
        "org.kde.StatusNotifierWatcher",
        "/StatusNotifierWatcher",
        "org.kde.StatusNotifierWatcher",
        "RegisteredStatusNotifierItems",
    );

    let mut items = Vec::new();
    for entry in registered.list() {
        let token = entry.text();
        if token.is_empty() {
            continue;
        }
        let (dest, path) = split_service(token);
        let fallback_label = token
            .rsplit('/')
            .next()
            .unwrap_or(token)
            .trim()
            .to_string();
        if fallback_label.is_empty() || fallback_label.contains(' ') {
            continue;
        }

        let title = bus
            .property(dest, &path, "org.kde.StatusNotifierItem", "Title")
            .text()
            .to_string();
        let id = bus
            .property(dest, &path, "org.kde.StatusNotifierItem", "Id")
            .text()
            .to_string();
        let icon_name = bus
            .property(dest, &path, "org.kde.StatusNotifierItem", "IconName")
            .text()
            .to_string();
        let icon_theme_path = bus
            .property(dest, &path, "org.kde.StatusNotifierItem", "IconThemePath")
            .text()
            .to_string();
        let menu_raw = bus
            .property(dest, &path, "org.kde.StatusNotifierItem", "Menu")
            .text()
            .to_string();
        let item_is_menu = bus
            .property(dest, &path, "org.kde.StatusNotifierItem", "ItemIsMenu")
            .bool();
        let (has_activate, has_context_menu) = inspect_sni_methods(&bus, dest, &path);

        let menu_path = (!menu_raw.is_empty() && menu_raw != "/NO_DBUSMENU").then_some(menu_raw);

        let label = if !title.is_empty() {
            title
        } else if !id.is_empty() {
            id.clone()
        } else {
            fallback_label
        };

        let icon_path = resolve_icon(
            &bus,
            dest,
            &path,
            if id.is_empty() { &label } else { &id },
            &icon_name,
            &icon_theme_path,
        );

        items.push(TrayItem {
            service: token.to_string(),
            label,
            icon_path,
            icon_glyph: "󰀻",
            menu_path,
            item_is_menu,
            has_activate,
            has_context_menu,
        });
    }

    if Tray::read().items != items {
        Tray::write().items = items;
    }
}

pub fn activate(service: &str) {
    call_sni_point_method(service, "Activate");
}

pub fn context_menu(service: &str) {
    call_sni_point_method(service, "ContextMenu");
}

fn call_sni_point_method(service: &str, method: &str) {
    let (bus, path) = split_service(service);
    let escaped_bus = bus.replace('\'', "");
    let escaped_path = path.replace('\'', "");
    amane::spawn(&format!(
        "gdbus call --session --dest '{escaped_bus}' --object-path '{escaped_path}' --method org.kde.StatusNotifierItem.{method} 0 0"
    ));
}

pub fn fetch_menu(service: &str, menu_path: &str) -> Vec<MenuEntry> {
    let (dest, _) = split_service(service);
    let bus = Bus::session();

    let _ = bus.call(
        dest,
        menu_path,
        "com.canonical.dbusmenu",
        "AboutToShow",
        &[Argument::Int(0)],
    );

    let reply = bus.call(
        dest,
        menu_path,
        "com.canonical.dbusmenu",
        "GetLayout",
        &[
            Argument::Int(0),
            Argument::Int(1),
            Argument::TextList(Vec::new()),
        ],
    );

    // GetLayout returns (u revision, (i id, a{sv} props, av children))
    let parts = reply.list();
    if parts.len() < 2 {
        return Vec::new();
    }
    let root = parts[1].list();
    if root.len() < 3 {
        return Vec::new();
    }

    let mut entries = Vec::new();
    for child in root[2].list() {
        let fields = child.list();
        if fields.len() < 2 {
            continue;
        }
        let id = fields[0].number() as i32;
        let props = &fields[1];

        if let Value::Bool(false) = props.get("visible") {
            continue;
        }

        if props.get("type").text() == "separator" {
            if !entries.is_empty() && !matches!(entries.last(), Some(MenuEntry::Separator)) {
                entries.push(MenuEntry::Separator);
            }
            continue;
        }

        let raw_label = props.get("label").text();
        let label = strip_mnemonic(raw_label);
        if label.is_empty() {
            continue;
        }

        let enabled = match props.get("enabled") {
            Value::Bool(v) => *v,
            _ => true,
        };
        let has_submenu = props.get("children-display").text() == "submenu";

        entries.push(MenuEntry::Item {
            id,
            label,
            enabled,
            has_submenu,
        });
    }

    while matches!(entries.last(), Some(MenuEntry::Separator)) {
        entries.pop();
    }

    entries
}

pub fn trigger_menu_item(service: String, menu_path: String, id: i32) {
    std::thread::spawn(move || {
        let (dest, _) = split_service(&service);
        Bus::session().call(
            dest,
            &menu_path,
            "com.canonical.dbusmenu",
            "Event",
            &[
                Argument::Int(id),
                Argument::Text(String::from("clicked")),
                Argument::Variant(Box::new(Argument::Text(String::new()))),
                Argument::Unsigned(0),
            ],
        );
    });
}

fn inspect_sni_methods(bus: &Bus, dest: &str, path: &str) -> (bool, bool) {
    let xml = bus.call(
        dest,
        path,
        "org.freedesktop.DBus.Introspectable",
        "Introspect",
        &[],
    );
    let text = xml.text();
    let sni_section = text
        .split_once("name=\"org.kde.StatusNotifierItem\"")
        .or_else(|| text.split_once("name='org.kde.StatusNotifierItem'"))
        .map(|(_, rest)| rest.split_once("</interface>").map_or(rest, |(body, _)| body))
        .unwrap_or("");

    let has_activate =
        sni_section.contains("name=\"Activate\"") || sni_section.contains("name='Activate'");
    let has_context_menu = sni_section.contains("name=\"ContextMenu\"")
        || sni_section.contains("name='ContextMenu'");

    (has_activate, has_context_menu)
}

fn strip_mnemonic(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '_' {
            if let Some(&next) = chars.peek() {
                if next == '_' {
                    out.push('_');
                    chars.next();
                }
                continue;
            }
        }
        out.push(ch);
    }
    out.trim().to_string()
}

fn split_service(service: &str) -> (&str, String) {
    match service.split_once('/') {
        Some((b, p)) => (b, format!("/{p}")),
        None => (service, String::from("/StatusNotifierItem")),
    }
}

fn resolve_icon(
    bus: &Bus,
    dest: &str,
    path: &str,
    key: &str,
    icon_name: &str,
    icon_theme_path: &str,
) -> Option<PathBuf> {
    if !icon_name.is_empty() {
        let direct = Path::new(icon_name);
        if direct.is_absolute() && is_readable_image(direct) {
            return Some(direct.to_path_buf());
        }

        if !icon_theme_path.is_empty()
            && let Some(found) = find_in_dir(Path::new(icon_theme_path), icon_name)
        {
            return Some(found);
        }
    }

    let pixmap = bus.property(dest, path, "org.kde.StatusNotifierItem", "IconPixmap");
    if let Some(png_path) = write_best_pixmap(key, &pixmap) {
        return Some(png_path);
    }

    None
}

fn is_readable_image(path: &Path) -> bool {
    path.is_file()
        && matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("png" | "jpg" | "jpeg" | "svg")
        )
}

fn find_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if is_readable_image(&exact) {
        return Some(exact);
    }
    for ext in ["png", "svg", "jpg", "jpeg"] {
        let candidate = dir.join(format!("{name}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn write_best_pixmap(key: &str, value: &Value) -> Option<PathBuf> {
    let mut best: Option<(i64, u32, u32, &[Value])> = None;

    for entry in value.list() {
        let fields = entry.list();
        if fields.len() != 3 {
            continue;
        }
        let w = fields[0].number() as i64;
        let h = fields[1].number() as i64;
        if w <= 0 || h <= 0 || w > i64::from(MAX_PIXMAP_DIM) || h > i64::from(MAX_PIXMAP_DIM) {
            continue;
        }
        let pixels = fields[2].list();
        let expected = (w as usize) * (h as usize) * 4;
        if pixels.len() != expected {
            continue;
        }
        let score = if w >= TARGET_ICON_SIZE {
            w - TARGET_ICON_SIZE
        } else {
            10_000 + (TARGET_ICON_SIZE - w)
        };
        if best.is_none_or(|(best_score, _, _, _)| score < best_score) {
            best = Some((score, w as u32, h as u32, pixels));
        }
    }

    let (_, width, height, raw_pixels) = best?;

    // SNI IconPixmap is network byte order (big-endian) ARGB32 -> RGBA.
    let mut rgba = Vec::with_capacity(raw_pixels.len());
    for chunk in raw_pixels.chunks_exact(4) {
        let a = chunk[0].number() as u8;
        let r = chunk[1].number() as u8;
        let g = chunk[2].number() as u8;
        let b = chunk[3].number() as u8;
        rgba.extend_from_slice(&[r, g, b, a]);
    }

    let cache_dir = cache_dir()?;
    fs::create_dir_all(&cache_dir).ok()?;

    let safe_key: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let hash = fnv1a(&rgba);
    let out_path = cache_dir.join(format!("{safe_key}-{width}x{height}-{hash:016x}.png"));
    if !out_path.is_file() {
        let png = encode_rgba_png(width, height, &rgba);
        fs::write(&out_path, png).ok()?;
    }
    Some(out_path)
}

fn cache_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CACHE_HOME") {
        return Some(PathBuf::from(dir).join("amane").join("tray"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache").join("amane").join("tray"))
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

// Encodes RGBA pixels into an uncompressed (stored DEFLATE) PNG with zero extra dependencies.
fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = width as usize * 4;
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    for row in rgba.chunks_exact(stride) {
        raw.push(0); // filter type: None
        raw.extend_from_slice(row);
    }

    let zlib = zlib_store(&raw);
    let mut out = Vec::with_capacity(64 + zlib.len());
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // color type: RGBA
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", &zlib);
    write_chunk(&mut out, b"IEND", &[]);
    out
}

fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + (data.len() / 65535 + 1) * 5 + 6);
    out.extend_from_slice(&[0x78, 0x01]); // zlib header: DEFLATE, 32K window, no compression

    if data.is_empty() {
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xFF, 0xFF]);
    } else {
        let mut offset = 0;
        while offset < data.len() {
            let end = (offset + 65535).min(data.len());
            let chunk = &data[offset..end];
            let is_final = end == data.len();
            let len = chunk.len() as u16;
            let nlen = !len;
            out.push(u8::from(is_final));
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&nlen.to_le_bytes());
            out.extend_from_slice(chunk);
            offset = end;
        }
    }

    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn write_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in kind.iter().chain(data.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}
