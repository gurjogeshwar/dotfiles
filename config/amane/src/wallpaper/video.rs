use std::process::{Child, Command};
use std::sync::Mutex;

static MPV_CHILD: Mutex<Option<Child>> = Mutex::new(None);
static CURRENT_VIDEO: Mutex<String> = Mutex::new(String::new());

pub fn is_video(path: &str) -> bool {
    let low = path.to_lowercase();
    low.ends_with(".mp4") || low.ends_with(".webm") || low.ends_with(".mkv")
}

pub fn active() -> bool {
    CURRENT_VIDEO
        .lock()
        .map(|s| !s.is_empty())
        .unwrap_or(false)
}

pub fn sync(path: &str) {
    let want_video = is_video(path) && std::path::Path::new(path).is_file();

    let already = CURRENT_VIDEO
        .lock()
        .map(|s| s.as_str() == path)
        .unwrap_or(false);
    if want_video && already {
        return;
    }

    stop();

    if !want_video {
        return;
    }

    if let Ok(mut guard) = MPV_CHILD.lock() {
        if let Ok(child) = Command::new("mpvpaper")
            .args([
                "-o",
                "no-audio loop hwdec=auto-safe profile=fast",
                "*",
                path,
            ])
            .spawn()
        {
            *guard = Some(child);
            if let Ok(mut cur) = CURRENT_VIDEO.lock() {
                *cur = path.to_string();
            }
        }
    }
}

pub fn stop() {
    if let Ok(mut guard) = MPV_CHILD.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    if let Ok(mut cur) = CURRENT_VIDEO.lock() {
        cur.clear();
    }
}
