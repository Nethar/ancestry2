//! Video z rodokmenu (jádro: `atavia_core::video`). Snímky kreslí a kóduje okno
//! programu (WebCodecs); sem přijde hotové MP4 k uložení. Kde prohlížeč kódovat
//! neumí (část Linuxů), pošle okno snímky jako JPEG a video složí `ffmpeg`.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use atavia_core::calendar::Ymd;
use atavia_core::video::{VideoData, VideoOptions};
use tauri::State;
use tauri::ipc::{InvokeBody, Request};

use crate::{AppState, UiError, read_tree, ui_error};

#[tauri::command]
pub fn video_data(
    person: i64,
    options: VideoOptions,
    today: Ymd,
    state: State<AppState>,
) -> Result<Option<VideoData>, UiError> {
    read_tree(&state, |s| s.video_data(person, &options, today))
}

fn save_failed(detail: impl std::fmt::Display) -> UiError {
    ui_error(atavia_core::tr!("app.save_failed", detail = detail))
}

/// Cesta z hlavičky `path` (v okně zakódovaná přes encodeURIComponent).
fn header_path(request: &Request<'_>) -> Result<String, UiError> {
    let raw = request
        .headers()
        .get("path")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| save_failed("path"))?;
    Ok(percent_decode(raw))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn body<'a>(request: &'a Request<'a>) -> Result<&'a [u8], UiError> {
    match request.body() {
        InvokeBody::Raw(data) => Ok(data),
        InvokeBody::Json(_) => Err(save_failed("body")),
    }
}

/// Uloží hotové video (tělo požadavku) do souboru z hlavičky `path`.
#[tauri::command]
pub fn video_save(request: Request<'_>) -> Result<(), UiError> {
    let path = header_path(&request)?;
    atavia_core::safety::write_bytes_atomic(Path::new(&path), body(&request)?).map_err(save_failed)
}

static FFMPEG: Mutex<Option<Child>> = Mutex::new(None);
/// Dočasný soubor WAV s hudbou pro příští video složené ffmpegem.
static AUDIO: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

fn remove_audio() {
    if let Some(p) = AUDIO.lock().expect("zámek hudby").take() {
        let _ = std::fs::remove_file(p);
    }
}

/// Uloží hudbu (WAV v těle požadavku), kterou `video_ffmpeg_start` přimíchá do videa.
#[tauri::command]
pub fn video_ffmpeg_audio(request: Request<'_>) -> Result<(), UiError> {
    remove_audio();
    let path = std::env::temp_dir().join(format!("atavia-hudba-{}.wav", std::process::id()));
    std::fs::write(&path, body(&request)?).map_err(save_failed)?;
    *AUDIO.lock().expect("zámek hudby") = Some(path);
    Ok(())
}

/// Je k dispozici `ffmpeg` (náhradní cesta, když okno neumí kódovat video)?
#[tauri::command]
pub fn video_ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Spustí `ffmpeg`, který z JPEG snímků složí MP4 (H.264) do `path`.
#[tauri::command]
pub fn video_ffmpeg_start(path: String, fps: u32) -> Result<(), UiError> {
    let mut guard = FFMPEG.lock().expect("zámek ffmpeg");
    if let Some(mut old) = guard.take() {
        let _ = old.kill();
    }
    let audio = AUDIO.lock().expect("zámek hudby").clone();
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-loglevel",
        "error",
        "-f",
        "image2pipe",
        "-c:v",
        "mjpeg",
    ])
    .args(["-framerate", &fps.to_string(), "-i", "-"]);
    if let Some(a) = &audio {
        cmd.arg("-i")
            .arg(a)
            .args(["-c:a", "aac", "-b:a", "128k", "-shortest"]);
    }
    let child = cmd
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20"])
        .args(["-movflags", "+faststart"])
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(save_failed)?;
    *guard = Some(child);
    Ok(())
}

/// Další snímek (JPEG v těle požadavku).
#[tauri::command]
pub fn video_ffmpeg_frame(request: Request<'_>) -> Result<(), UiError> {
    let mut guard = FFMPEG.lock().expect("zámek ffmpeg");
    let child = guard.as_mut().ok_or_else(|| save_failed("ffmpeg"))?;
    let stdin = child.stdin.as_mut().ok_or_else(|| save_failed("ffmpeg"))?;
    stdin.write_all(body(&request)?).map_err(save_failed)
}

/// Dokončí video (`cancel` = zahodit).
#[tauri::command]
pub fn video_ffmpeg_finish(cancel: bool) -> Result<(), UiError> {
    remove_audio();
    let Some(mut child) = FFMPEG.lock().expect("zámek ffmpeg").take() else {
        return Ok(());
    };
    if cancel {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(());
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().map_err(save_failed)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(save_failed(String::from_utf8_lossy(&out.stderr).trim()))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decodes_path() {
        assert_eq!(
            super::percent_decode("%2FUsers%2Fm%2FVideo%20%C5%99%C3%ADjen.mp4"),
            "/Users/m/Video říjen.mp4"
        );
    }
}
