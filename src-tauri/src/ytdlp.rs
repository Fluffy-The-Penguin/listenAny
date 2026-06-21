use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use crate::models::{AudioStream, SearchResult};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

static YTDLP_PATH: OnceLock<PathBuf> = OnceLock::new();
static STREAM_CACHE: OnceLock<Mutex<HashMap<String, (AudioStream, Instant)>>> = OnceLock::new();

const CACHE_TTL_SECS: u64 = 600;

pub fn set_path(path: PathBuf) {
    let _ = YTDLP_PATH.set(path);
    STREAM_CACHE.set(Mutex::new(HashMap::new())).ok();
}

fn cache() -> &'static Mutex<HashMap<String, (AudioStream, Instant)>> {
    STREAM_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn find_ytdlp() -> PathBuf {
    if let Some(path) = YTDLP_PATH.get() {
        if path.exists() {
            return path.clone();
        }
    }
    for name in &["yt-dlp", "yt-dlp.exe"] {
        if let Ok(output) = Command::new(name).arg("--version").output() {
            if output.status.success() {
                return PathBuf::from(name);
            }
        }
    }
    PathBuf::from("yt-dlp.exe")
}

fn new_cmd() -> Command {
    let yt = find_ytdlp();
    let mut cmd = Command::new(&yt);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn search_blocking(query: &str, max_results: u32) -> Result<Vec<SearchResult>, String> {
    let output = new_cmd()
        .args([
            "--dump-json",
            "--no-download",
            "--ignore-errors",
            "--no-playlist",
            "--no-warnings",
            &format!("ytsearch{}:{}", max_results, query),
        ])
        .output()
        .map_err(|e| format!("Failed to run yt-dlp: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut results = Vec::new();

    for line in stdout.lines() {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
            let id = json["id"].as_str().unwrap_or("").to_string();
            if id.is_empty() { continue; }
            results.push(SearchResult {
                id: id.clone(),
                title: json["title"].as_str().unwrap_or("Unknown").to_string(),
                artist: json["channel"].as_str().unwrap_or("Unknown").to_string(),
                artist_id: json["channel_id"].as_str().map(|s| s.to_string()).filter(|s| !s.is_empty()),
                duration: json["duration"].as_i64().unwrap_or(0),
                thumbnail: format!("https://img.youtube.com/vi/{}/hqdefault.jpg", id),
                url: format!("https://youtube.com/watch?v={}", id),
            });
        }
    }
    Ok(results)
}

fn get_stream_from_ytdlp(video_id: &str) -> Result<AudioStream, String> {
    let url = format!("https://youtube.com/watch?v={}", video_id);

    // Run info and URL fetch in parallel
    let url_clone = url.clone();

    let info_thread = std::thread::spawn(move || {
        new_cmd()
            .args([
                "--dump-json",
                "--no-download",
                "--no-playlist",
                "--no-warnings",
                &url_clone,
            ])
            .output()
    });

    let audio_output = new_cmd()
        .args([
            "-f", "bestaudio[ext=m4a]/bestaudio/best",
            "--get-url",
            "--no-playlist",
            "--no-warnings",
            &url,
        ])
        .output()
        .map_err(|e| format!("Failed to get audio URL: {}", e))?;

    if !audio_output.status.success() {
        let stderr = String::from_utf8_lossy(&audio_output.stderr);
        return Err(format!("yt-dlp audio error: {}", stderr));
    }

    let stream_url = String::from_utf8_lossy(&audio_output.stdout).trim().to_string();

    let info_output = info_thread.join()
        .map_err(|_| "Info thread panicked".to_string())?
        .map_err(|e| format!("Failed to get video info: {}", e))?;

    if !info_output.status.success() {
        let stderr = String::from_utf8_lossy(&info_output.stderr);
        return Err(format!("yt-dlp info error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&info_output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse video info: {}", e))?;

    let stream = AudioStream {
        url: stream_url,
        title: json["title"].as_str().unwrap_or("Unknown").to_string(),
        artist: json["channel"].as_str().unwrap_or("Unknown").to_string(),
        duration: json["duration"].as_i64().unwrap_or(0),
        thumbnail: format!("https://img.youtube.com/vi/{}/hqdefault.jpg", video_id),
        ext: json["ext"].as_str().unwrap_or("m4a").to_string(),
    };

    // Cache it
    if let Ok(mut cache) = cache().lock() {
        cache.insert(video_id.to_string(), (stream.clone(), Instant::now()));
    }

    Ok(stream)
}

pub fn get_audio_stream_blocking(video_id: &str) -> Result<AudioStream, String> {
    // Check cache first
    if let Ok(mut cache) = cache().lock() {
        if let Some((stream, time)) = cache.get(video_id) {
            if time.elapsed().as_secs() < CACHE_TTL_SECS {
                return Ok(stream.clone());
            }
            cache.remove(video_id);
        }
    }

    get_stream_from_ytdlp(video_id)
}

pub fn download_audio_blocking(video_id: &str, output_dir: &str) -> Result<String, String> {
    let url = format!("https://youtube.com/watch?v={}", video_id);
    let template = format!("{}/%(title)s.%(ext)s", output_dir);

    let output = new_cmd()
        .args([
            "-f", "bestaudio[ext=m4a]/bestaudio/best",
            "-o", &template,
            "--no-playlist",
            "--no-warnings",
            "--print", "filename",
            &url,
        ])
        .output()
        .map_err(|e| format!("Failed to download: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Download error: {}", stderr));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn get_playlist_tracks_blocking(url: &str) -> Result<Vec<SearchResult>, String> {
    let output = new_cmd()
        .args([
            "--dump-json",
            "--no-download",
            "--ignore-errors",
            "--no-warnings",
            "--flat-playlist",
            url,
        ])
        .output()
        .map_err(|e| format!("Failed to run yt-dlp: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut results = Vec::new();

    for line in stdout.lines() {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
            let id = json["id"].as_str().unwrap_or("").to_string();
            if id.is_empty() { continue; }
            let artist = json["channel"].as_str().unwrap_or("Unknown").to_string();
            results.push(SearchResult {
                id: id.clone(),
                title: json["title"].as_str().unwrap_or("Unknown").to_string(),
                artist: artist.clone(),
                artist_id: json["channel_id"].as_str().map(|s| s.to_string()).filter(|s| !s.is_empty()),
                duration: json["duration"].as_i64().unwrap_or(0),
                thumbnail: format!("https://img.youtube.com/vi/{}/hqdefault.jpg", id),
                url: format!("https://youtube.com/watch?v={}", id),
            });
        }
    }

    if results.is_empty() {
        Err("No tracks found".to_string())
    } else {
        Ok(results)
    }
}

pub fn check_ytdlp_blocking() -> Result<String, String> {
    let output = new_cmd()
        .args(["--version"])
        .output()
        .map_err(|e| format!("yt-dlp not found: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err("yt-dlp not found".to_string())
    }
}
