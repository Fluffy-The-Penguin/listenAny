use crate::models::*;
use std::collections::HashMap;
use std::sync::Mutex;
use reqwest::Client;
use serde_json::{json, Value};
use std::sync::OnceLock;

const API_KEY: &str = "AIzaSyAO_FJ2SlqU8Q4STEHLGCilw_Y9_11qcW8";
const BASE: &str = "https://youtubei.googleapis.com/youtubei/v1";

static HTTP: OnceLock<Client> = OnceLock::new();
static VISITOR: OnceLock<String> = OnceLock::new();

fn http() -> &'static Client {
    HTTP.get_or_init(|| {
        Client::builder()
            .cookie_store(true)
            .user_agent("com.google.android.youtube/19.09.37 (Linux; U; Android 14; Pixel 8 Build/AP2A.240605.024)")
            .build()
            .unwrap_or_else(|_| Client::new())
    })
}

pub fn set_visitor_data(vd: String) {
    let _ = VISITOR.set(vd);
}

fn visitor_data() -> &'static str {
    VISITOR.get_or_init(|| {
        "Cgt0eXBlZnJvbWdvb2QxMjM0NTY".into()
    })
}

/// Called on app startup to register a visitor ID with YouTube
pub async fn init_visitor() {
    let payload = json!({
        "context": {
            "client": {
                "clientName": "ANDROID",
                "clientVersion": "19.09.37",
                "osName": "Android",
                "osVersion": "14",
                "platform": "MOBILE",
                "androidSdkVersion": 34,
                "deviceModel": "Pixel 8",
                "hl": "en",
                "gl": "US"
            }
        }
    });

    let url = format!("{}/account/accounts_list?key={}&prettyPrint=false", BASE, API_KEY);
    if let Ok(resp) = http()
        .post(&url)
        .json(&payload)
        .header("Content-Type", "application/json")
        .send()
        .await
    {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(vd) = body["visitorData"].as_str() {
                log::info!("Registered visitor ID: {}", vd);
                set_visitor_data(vd.to_string());
                return;
            }
        }
    }
    log::info!("Using default visitor ID");
}

fn android_ctx() -> Value {
    json!({
        "client": {
            "clientName": "ANDROID",
            "clientVersion": "19.09.37",
            "osName": "Android",
            "osVersion": "14",
            "platform": "MOBILE",
            "androidSdkVersion": 34,
            "deviceModel": "Pixel 8",
            "hl": "en",
            "gl": "US",
            "visitorData": visitor_data()
        }
    })
}

fn ytm_ctx() -> Value {
    json!({
        "client": {
            "clientName": "WEB_REMIX",
            "clientVersion": "1.20250101.00.00",
            "hl": "en",
            "gl": "US",
            "visitorData": visitor_data(),
            "osName": "Windows",
            "osVersion": "10.0",
            "platform": "DESKTOP",
            "browserName": "Chrome",
            "browserVersion": "120.0.0.0"
        }
    })
}

fn web_ctx() -> Value {
    json!({
        "client": {
            "clientName": "WEB",
            "clientVersion": "2.20250101.00.00",
            "hl": "en",
            "gl": "US",
            "visitorData": visitor_data(),
            "osName": "Windows",
            "osVersion": "10.0",
            "platform": "DESKTOP",
            "browserName": "Chrome",
            "browserVersion": "120.0.0.0"
        }
    })
}

fn headers(req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    req
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("Origin", "https://music.youtube.com")
        .header("X-YouTube-Client-Name", "1")
        .header("X-YouTube-Client-Version", "19.09.37")
}

async fn post(action: &str, context: Value, extra: Value) -> Result<Value, String> {
    let mut payload = json!({ "context": context });
    if let Some(obj) = extra.as_object() {
        for (k, v) in obj {
            payload[k] = v.clone();
        }
    }

    let url = format!("{}/{}?key={}&prettyPrint=false", BASE, action, API_KEY);
    let resp = headers(http().post(&url).json(&payload))
        .send()
        .await
        .map_err(|e| format!("HTTP error: {}", e))?;

    let status = resp.status();
    let body: Value = resp.json().await.map_err(|e| format!("Parse error: {}", e))?;

    if !status.is_success() {
        let err = body["error"]["message"].as_str().unwrap_or("unknown");
        log::warn!("InnerTube {} ({}): {}", action, status, err);
    }

    Ok(body)
}

pub async fn search_all(query: &str) -> Result<crate::models::SearchResults, String> {
    let body = post("search", ytm_ctx(), json!({"query": query})).await?;
    let mut sections = Vec::new();
    let mut all = Vec::new();

    if let Some(contents) = body.pointer("/contents/sectionListRenderer/contents").and_then(|c| c.as_array()) {
        for section in contents {
            if let Some(shelf) = section.get("musicShelfRenderer") {
                let shelf_title = shelf["title"]["runs"][0]["text"].as_str().unwrap_or("").to_string();
                if shelf_title.is_empty() { continue; }
                let mut items = Vec::new();
                if let Some(contents) = shelf["contents"].as_array() {
                    for item in contents {
                        if let Some(entry) = parse_ytm_entry(item) {
                            items.push(entry.clone());
                            all.push(entry);
                        }
                    }
                }
                if !items.is_empty() {
                    sections.push(BrowseSection { title: shelf_title, items });
                }
            }
        }
    }

    if sections.is_empty() || all.is_empty() {
        if let Ok(items) = do_search(&json!({"query": query})).await {
            if !items.is_empty() {
                all = items.clone();
                sections.push(BrowseSection { title: "Results".into(), items });
            }
        }
    }

    Ok(crate::models::SearchResults { sections, all })
}

async fn do_search(extra: &serde_json::Value) -> Result<Vec<SearchResult>, String> {
    let body = post("search", ytm_ctx(), extra.clone()).await?;
    let mut results = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    // Try all possible section paths
    let sections = body.pointer("/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .or_else(|| body.pointer("/contents/sectionListRenderer/contents"))
        .or_else(|| body.pointer("/contents"))
        .and_then(|c| c.as_array())
        .cloned()
        .unwrap_or_default();

    for section in &sections {
        // Try musicShelfRenderer (YTM songs/albums)
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if let Some(contents) = shelf.pointer("/contents").and_then(|c| c.as_array()) {
                for item in contents {
                    if let Some(entry) = parse_ytm_entry(item) {
                        if seen_ids.insert(entry.id.clone()) {
                            results.push(entry);
                        }
                    }
                }
            }
        }
        // Try itemSectionRenderer (WEB videos/channels)
        if let Some(isec) = section.get("itemSectionRenderer") {
            if let Some(contents) = isec.pointer("/contents").and_then(|c| c.as_array()) {
                for item in contents {
                    if let Some(vr) = item.get("videoRenderer") {
                        if let Some(entry) = parse_web_entry(vr) {
                            if seen_ids.insert(entry.id.clone()) { results.push(entry); }
                        }
                    }
                    if let Some(cr) = item.get("channelRenderer") {
                        let ch_id = cr["channelId"].as_str().unwrap_or("").to_string();
                        if !ch_id.is_empty() && seen_ids.insert(ch_id.clone()) {
                            results.push(SearchResult {
                                id: ch_id.clone(), title: cr["title"]["runs"][0]["text"].as_str().unwrap_or("").to_string(),
                                artist: String::new(), artist_id: Some(ch_id.clone()),
                                duration: 0, thumbnail: cr["thumbnail"]["thumbnails"][0]["url"].as_str().unwrap_or("").to_string(),
                                url: format!("https://youtube.com/channel/{}", ch_id),
                            });
                        }
                    }
                }
            }
        }
    }

    // WEB fallback with twoColumnSearchResultsRenderer
    if results.len() < 5 {
        if let Ok(body2) = post("search", web_ctx(), extra.clone()).await {
            if let Some(contents) = body2.pointer("/contents/twoColumnSearchResultsRenderer/primaryContents/sectionListRenderer/contents").and_then(|c| c.as_array()) {
                for section in contents {
                    if let Some(items) = section.pointer("/itemSectionRenderer/contents").and_then(|c| c.as_array()) {
                        for item in items {
                            if let Some(vr) = item.get("videoRenderer") {
                                if let Some(entry) = parse_web_entry(vr) {
                                    if seen_ids.insert(entry.id.clone()) { results.push(entry); }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(results)
}

pub async fn get_stream(video_id: &str) -> Result<AudioStream, String> {
    let body = post("player", android_ctx(), json!({
        "videoId": video_id,
        "playbackContext": {
            "contentPlaybackContext": {
                "html5Preference": "SHORTS"
            }
        }
    })).await?;

    if body.get("error").is_some() {
        let msg = body["error"]["message"].as_str().unwrap_or("InnerTube error");
        return Err(format!("YouTube error: {}", msg));
    }

    let title = body["videoDetails"]["title"].as_str().unwrap_or("Unknown").to_string();
    let artist = body["videoDetails"]["author"].as_str().unwrap_or("Unknown").to_string();
    let duration = body["videoDetails"]["lengthSeconds"].as_str()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);

    let fmts = body["streamingData"]["adaptiveFormats"].as_array()
        .or_else(|| body["streamingData"]["formats"].as_array())
        .cloned();

    match fmts {
        Some(ref fmts) => {
            let url = pick_best_audio(fmts)
                .ok_or_else(|| "No audio format found in response".to_string())?;
            let ext = if url.contains("m4a") || url.contains("mp4") || url.contains("m4s") { "m4a" } else { "webm" };
            Ok(AudioStream { url, title, artist, duration, thumbnail: format!("https://img.youtube.com/vi/{}/hqdefault.jpg", video_id), ext: ext.into() })
        }
        None => Err("No streaming formats in response".to_string()),
    }
}

fn pick_best_audio(fmts: &[Value]) -> Option<String> {
    for &itag in &[140, 251, 250, 171, 141, 256, 258] {
        for f in fmts {
            if f["itag"].as_i64() == Some(itag) {
                if let Some(url) = f["url"].as_str() {
                    if !url.is_empty() { return Some(url.to_string()); }
                }
            }
        }
    }
    for f in fmts {
        if f["mimeType"].as_str().unwrap_or("").contains("audio") {
            if let Some(url) = f["url"].as_str() {
                if !url.is_empty() { return Some(url.to_string()); }
            }
        }
    }
    None
}

/// Parse a musicResponsiveListItemRenderer directly (no outer wrapper)
fn parse_ytm_entry(item: &Value) -> Option<SearchResult> {
    let mrlr = item.get("musicResponsiveListItemRenderer")?;
    parse_ytm_entry_raw(mrlr)
}

fn parse_ytm_entry_raw(mrlr: &Value) -> Option<SearchResult> {
    // Try to get a browse ID first (for albums, artists, playlists)
    let browse_id = mrlr.pointer("/navigationEndpoint/browseEndpoint/browseId")
        .and_then(|v| v.as_str()).filter(|s| !s.is_empty());
    // Try to get a video ID (for songs)
    let video_id = mrlr.pointer("/playlistItemData/videoId").and_then(|v| v.as_str())
        .or_else(|| mrlr.pointer("/navigationEndpoint/watchEndpoint/videoId").and_then(|v| v.as_str()))
        .filter(|s| !s.is_empty());

    let id = browse_id.or(video_id)?;
    if id.is_empty() { return None; }
    let (artist, artist_id) = extract_clean_artist(mrlr);
    // Try real thumbnail first, fallback to generated
    let real_thumb = mrlr.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
        .and_then(|v| v.as_str()).unwrap_or("");
    let thumb = if !real_thumb.is_empty() && real_thumb.starts_with("http") {
        real_thumb.to_string()
    } else if id.len() == 11 {
        format!("https://img.youtube.com/vi/{}/hqdefault.jpg", id)
    } else {
        String::new()
    };
    Some(SearchResult {
        id: id.to_string(),
        title: extract_text(mrlr, 0).unwrap_or_else(|| "Unknown".to_string()),
        artist,
        artist_id,
        duration: extract_duration(mrlr),
        thumbnail: thumb,
        url: format!("https://youtube.com/watch?v={}", id),
    })
}

fn parse_web_entry(vr: &Value) -> Option<SearchResult> {
    let id = vr["videoId"].as_str()?;
    if id.is_empty() { return None; }
    let title = vr["title"]["runs"][0]["text"].as_str()
        .or_else(|| vr["title"]["simpleText"].as_str())
        .unwrap_or("Unknown").to_string();
    let artist = vr["ownerText"]["runs"][0]["text"].as_str().unwrap_or("Unknown").to_string();
    let artist_id: Option<String> = vr["ownerText"]["runs"][0]["navigationEndpoint"]["browseEndpoint"]["browseId"].as_str().map(|s| s.to_string()).filter(|s| !s.is_empty());
    let thumb = vr["thumbnail"]["thumbnails"][0]["url"].as_str().unwrap_or("").to_string();
    let dur = vr["lengthText"]["simpleText"].as_str()
        .or_else(|| vr["lengthText"]["runs"][0]["text"].as_str())
        .unwrap_or("0:00");
    Some(SearchResult {
        id: id.to_string(),
        title,
        artist,
        artist_id,
        duration: parse_duration(dur),
        thumbnail: if thumb.starts_with("http") { thumb } else { format!("https://img.youtube.com/vi/{}/hqdefault.jpg", id) },
        url: format!("https://youtube.com/watch?v={}", id),
    })
}

fn extract_text(mrlr: &Value, idx: usize) -> Option<String> {
    let path = format!("/flexColumns/{}/musicResponsiveListItemFlexColumnRenderer/text/runs", idx);
    let runs = mrlr.pointer(&path)?.as_array()?;
    let text: String = runs.iter().filter_map(|r| r["text"].as_str()).collect();
    if text.is_empty() { None } else { Some(text) }
}

/// Extract clean artist name(s) from flex column 1, filtering out separators and duration runs
fn extract_clean_artist(mrlr: &Value) -> (String, Option<String>) {
    let path = "/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs";
    let runs = match mrlr.pointer(path).and_then(|v| v.as_array()) {
        Some(r) => r,
        None => return (extract_text(mrlr, 1).unwrap_or_default(), None),
    };
    let mut names = Vec::new();
    let mut first_id: Option<String> = None;
    for r in runs {
        let text = r["text"].as_str().unwrap_or("");
        if text.is_empty() { continue; }
        // Skip separator runs
        if text == "•" || text == "|" || text == "-" { continue; }
        // Skip duration-like runs (digits and colons only)
        if text.contains(':') && text.chars().all(|c| c.is_ascii_digit() || c == ':') { continue; }
        let browse_id = r["navigationEndpoint"]["browseEndpoint"]["browseId"]
            .as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
        if first_id.is_none() && browse_id.is_some() {
            first_id = browse_id;
        }
        names.push(text);
    }
    if names.is_empty() {
        (extract_text(mrlr, 1).unwrap_or_else(|| "Unknown".to_string()), first_id)
    } else {
        (names.join(", "), first_id)
    }
}

fn extract_duration(mrlr: &Value) -> i64 {
    let runs = mrlr.pointer("/flexColumns/2/musicResponsiveListItemFlexColumnRenderer/text/runs")
        .or_else(|| mrlr.pointer("/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs"))
        .and_then(|r| r.as_array());
    if let Some(runs) = runs {
        for r in runs {
            let t = r["text"].as_str().unwrap_or("");
            if t.contains(':') { return parse_duration(t); }
        }
    }
    0
}

fn parse_duration(s: &str) -> i64 {
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        3 => parts[0].parse::<i64>().unwrap_or(0) * 3600 + parts[1].parse::<i64>().unwrap_or(0) * 60 + parts[2].parse::<i64>().unwrap_or(0),
        2 => parts[0].parse::<i64>().unwrap_or(0) * 60 + parts[1].parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

pub async fn browse_mood(query: &str) -> Result<Vec<BrowseSection>, String> {
    let browse_id = match query {
        "home" => "FEmusic_home",
        "new_releases" => "FEmusic_new_releases",
        "moods" => "FEmusic_moods_and_genres",
        "popular" => "FEmusic_topsongs",
        _ => "FEmusic_home",
    };

    let body = post("browse", ytm_ctx(), json!({"browseId": browse_id})).await?;
    let mut sections = Vec::new();

    // Parse contents from the browse response
    let contents = body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .or_else(|| body.pointer("/contents/sectionListRenderer/contents"))
        .and_then(|c| c.as_array());

    if let Some(contents) = contents {
        for section in contents {
            // Try musicShelfRenderer (song lists)
            if let Some(shelf) = section.get("musicShelfRenderer") {
                let title = shelf["title"]["runs"][0]["text"].as_str()
                    .or_else(|| shelf["title"]["simpleText"].as_str())
                    .unwrap_or("")
                    .to_string();
                if title.is_empty() { continue; }

                let mut items = Vec::new();
                if let Some(contents) = shelf["contents"].as_array() {
                    for item in contents {
                        if let Some(entry) = parse_ytm_entry(item) {
                            items.push(entry);
                        }
                    }
                }
                if !items.is_empty() {
                    sections.push(BrowseSection { title, items });
                }
            }

            // Try musicCarouselShelfRenderer (horizontal carousels)
            if let Some(carousel) = section.get("musicCarouselShelfRenderer") {
                let title = carousel["header"]["musicCarouselShelfBasicHeaderRenderer"]["title"]["runs"][0]["text"].as_str()
                    .unwrap_or("")
                    .to_string();
                if title.is_empty() { continue; }

                let mut items = Vec::new();
                if let Some(contents) = carousel["contents"].as_array() {
                    for item in contents {
                        if let Some(entry) = parse_carousel_entry(item) {
                            items.push(entry);
                        }
                    }
                }
                if !items.is_empty() {
                    sections.push(BrowseSection { title, items });
                }
            }
        }
    }

    Ok(sections)
}

#[allow(unused_variables)]
fn parse_carousel_entry(item: &Value) -> Option<SearchResult> {
    // Try musicTwoRowItemRenderer format
    if let Some(two) = item.get("musicTwoRowItemRenderer") {
        let id = two.pointer("/navigationEndpoint/watchEndpoint/videoId")
            .or_else(|| two.pointer("/navigationEndpoint/browseEndpoint/browseId"))
            .and_then(|v| v.as_str())?;

        let title = two["title"]["runs"][0]["text"].as_str().unwrap_or("Unknown").to_string();
        let artist = two["subtitle"]["runs"][0]["text"].as_str().unwrap_or("").to_string();

        // Extract artist_id from subtitle navigation endpoint
        let artist_id: Option<String> = two.pointer("/subtitle/runs/0/navigationEndpoint/browseEndpoint/browseId")
            .and_then(|v| v.as_str()).map(|s| s.to_string()).filter(|s| !s.is_empty());

        let thumb = two.pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| two.pointer("/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        return Some(SearchResult {
            id: id.to_string(),
            title,
            artist,
            artist_id,
            duration: 0,
            thumbnail: if thumb.starts_with("http") { thumb } else { format!("https://img.youtube.com/vi/{}/hqdefault.jpg", id) },
            url: format!("https://youtube.com/watch?v={}", id),
        });
    }

    // Fallback to regular YTM entry
    if let Some(mrlr) = item.get("musicResponsiveListItemRenderer") {
        return parse_ytm_entry(item);
    }

    None
}

async fn load_continuation(token: &str) -> Result<Vec<SearchResult>, String> {
    let mut items = Vec::new();
    let mut current_token = Some(token.to_string());

    while let Some(tok) = current_token.take() {
        let body = post("browse", ytm_ctx(), json!({"continuation": tok})).await?;

        if let Some(contents) = body.pointer("/onResponseReceivedEndpoints/0/appendContinuationItemsAction/continuationItems")
            .or_else(|| body.pointer("/continuationContents/musicShelfContinuation/contents"))
            .and_then(|c| c.as_array())
        {
            for item in contents {
                if let Some(entry) = parse_ytm_entry(item) {
                    items.push(entry);
                }
            }

            current_token = body.pointer("/onResponseReceivedEndpoints/0/appendContinuationItemsAction/continuationItems/0/continuationEndpoint/continuationCommand/token")
                .or_else(|| body.pointer("/continuationContents/musicShelfContinuation/continuations/0/nextContinuationData/continuation"))
                .and_then(|v| v.as_str()).map(|s| s.to_string());
        }
    }

    Ok(items)
}

// Walk JSON tree to find any musicPlaylistShelfRenderer contents
fn find_playlist_tracks(body: &Value) -> (Vec<SearchResult>, String) {
    let mut tracks = Vec::new();
    let mut title = String::new();

    fn walk(value: &Value, tracks: &mut Vec<SearchResult>, title: &mut String) {
        match value {
            Value::Object(map) => {
                if let Some(pl) = map.get("musicPlaylistShelfRenderer") {
                    if let Some(contents) = pl.get("contents").and_then(|c| c.as_array()) {
                        for item in contents {
                            if let Some(entry) = parse_ytm_entry(item) {
                                tracks.push(entry);
                            }
                        }
                    }
                    if title.is_empty() {
                        if let Some(t) = pl.pointer("/title/runs/0/text").and_then(|v| v.as_str()) {
                            *title = t.to_string();
                        } else if let Some(t) = pl.pointer("/title/simpleText").and_then(|v| v.as_str()) {
                            *title = t.to_string();
                        } else if let Some(t) = pl.pointer("/header/runs/0/text").and_then(|v| v.as_str()) {
                            *title = t.to_string();
                        } else if let Some(t) = pl.pointer("/header/musicPlaylistShelfBasicHeaderRenderer/title/runs/0/text").and_then(|v| v.as_str()) {
                            *title = t.to_string();
                        }
                    }
                    // Don't return early — there might be more sections
                }
                if let Some(mrl) = map.get("musicShelfRenderer") {
                    if let Some(contents) = mrl.get("contents").and_then(|c| c.as_array()) {
                        for item in contents {
                            if let Some(entry) = parse_ytm_entry(item) {
                                tracks.push(entry);
                            }
                        }
                    }
                }
                for (_, v) in map {
                    walk(v, tracks, title);
                }
            }
            Value::Array(arr) => {
                for v in arr {
                    walk(v, tracks, title);
                }
            }
            _ => {}
        }
    }

    walk(body, &mut tracks, &mut title);
    (tracks, title)
}

pub async fn browse_by_id(browse_id: &str) -> Result<BrowseContent, String> {
    let body = post("browse", ytm_ctx(), json!({"browseId": browse_id})).await?;

    if body.get("error").is_some() {
        return Err(body["error"]["message"].as_str().unwrap_or("browse error").to_string());
    }

    // Determine content type by browse ID
    let is_artist = browse_id.starts_with("UC");

    let tab = body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content")
        .or_else(|| body.pointer("/contents"));

    let section_list = match tab {
        Some(t) => t,
        None => return Err("No content".into()),
    };

    // Try artist page (has musicVisualHeaderRenderer or UC prefix)
    let artist_header = body.pointer("/header/musicVisualHeaderRenderer")
        .or_else(|| body.pointer("/header/musicResponsiveHeaderRenderer"));

    if is_artist || artist_header.is_some() {
        let header = artist_header.unwrap_or(&body);
        let name = header.pointer("/title/runs/0/text").and_then(|v| v.as_str())
            .or_else(|| header.pointer("/title/simpleText").and_then(|v| v.as_str()))
            .or_else(|| body.pointer("/microformat/microformatDataRenderer/title").and_then(|v| v.as_str()))
            .unwrap_or("Artist").to_string();
        let thumb = header.pointer("/foregroundThumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| header.pointer("/thumbnail/thumbnails/0/url"))
            .or_else(|| body.pointer("/microformat/microformatDataRenderer/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str()).unwrap_or("").to_string();
        let subs = header.pointer("/subtitle/runs/0/text").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let description = header.pointer("/description/runs/0/text").and_then(|v| v.as_str()).unwrap_or("").to_string();

        let mut top_songs = Vec::new();
        let mut albums: Vec<BrowseSection> = Vec::new();
        let mut singles = Vec::new();
        let mut videos = Vec::new();
        let mut live = Vec::new();
        let mut featured_on: Vec<BrowseSection> = Vec::new();
        let mut playlists_by_artist: Vec<BrowseSection> = Vec::new();
        let mut fans_like = Vec::new();
        let mut top_songs_continuation: Option<String> = None;

        let classify = |title: &str| -> &str {
            let t = title.to_lowercase();
            if t.contains("song") || t.contains("top") || t.contains("popular") { "songs" }
            else if t.contains("album") || t.contains("ep") || t.contains("release") { "albums" }
            else if t.contains("single") { "singles" }
            else if t.contains("live") || t.contains("performance") || t.contains("concert") { "live" }
            else if t.contains("video") || t.contains("music video") { "videos" }
            else if t.contains("featured") || t.contains("appears") || t.contains("appearance") { "featured" }
            else if t.contains("playlist") || t.contains("radio") { "playlists" }
            else if t.contains("fan") || t.contains("similar") || t.contains("like") || t.contains("related") { "fans" }
            else { "other" }
        };

        if let Some(contents) = section_list.pointer("/sectionListRenderer/contents").and_then(|c| c.as_array()) {
            for section in contents {
                // musicShelfRenderer (track lists)
                if let Some(shelf) = section.get("musicShelfRenderer") {
                    let shelf_title = shelf["title"]["runs"][0]["text"].as_str().unwrap_or("").to_string();
                    let mut items = Vec::new();
                    if let Some(contents) = shelf["contents"].as_array() {
                        for item in contents {
                            if let Some(entry) = parse_ytm_entry(item) {
                                let entry = if entry.artist.is_empty() || entry.artist == "Unknown" {
                                    SearchResult { artist: name.clone(), artist_id: Some(browse_id.to_string()), ..entry }
                                } else { entry };
                                items.push(entry);
                            }
                        }
                    }
                    match classify(&shelf_title) {
                        "songs" => {
                            top_songs = items;
                            top_songs_continuation = shelf.pointer("/continuations/0/nextContinuationData/continuation")
                                .and_then(|v| v.as_str()).map(|s| s.to_string());
                        }
                        "singles" => singles = items,
                        "videos" => videos = items,
                        "live" => live = items,
                        "fans" => fans_like = items,
                        _ => {
                            if !items.is_empty() && shelf_title.contains("album") || shelf_title.contains("release") {
                                albums.push(BrowseSection { title: shelf_title, items });
                            } else if !items.is_empty() {
                                // Put in misc albums section
                                if shelf_title.contains("playlist") || shelf_title.contains("radio") {
                                    playlists_by_artist.push(BrowseSection { title: shelf_title, items });
                                } else {
                                    albums.push(BrowseSection { title: shelf_title, items });
                                }
                            }
                        }
                    }
                }
                // musicCarouselShelfRenderer (horizontal scroll)
                if let Some(carousel) = section.get("musicCarouselShelfRenderer") {
                    let car_title = carousel.pointer("/header/musicCarouselShelfBasicHeaderRenderer/title/runs/0/text")
                        .and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let mut items = Vec::new();
                    if let Some(contents) = carousel["contents"].as_array() {
                        for item in contents {
                            if let Some(entry) = parse_carousel_entry(item) {
                                items.push(entry);
                            }
                        }
                    }
                    if items.is_empty() { continue; }
                    match classify(&car_title) {
                        "albums" | "singles" | "releases" => albums.push(BrowseSection { title: car_title, items }),
                        "videos" => videos = items,
                        "live" => live = items,
                        "featured" => featured_on.push(BrowseSection { title: car_title, items }),
                        "playlists" => playlists_by_artist.push(BrowseSection { title: car_title, items }),
                        "fans" => fans_like = items,
                        _ => albums.push(BrowseSection { title: car_title, items }),
                    }
                }
            }
        }

        // Load continuation for more top songs
        if let Some(token) = top_songs_continuation {
            if let Ok(more_songs) = load_continuation(&token).await {
                for song in more_songs {
                    let entry = if song.artist.is_empty() || song.artist == "Unknown" {
                        SearchResult { artist: name.clone(), artist_id: Some(browse_id.to_string()), ..song }
                    } else { song };
                    if !top_songs.iter().any(|s: &SearchResult| s.id == entry.id) {
                        top_songs.push(entry);
                    }
                }
            }
        }

        return Ok(BrowseContent::Artist(ArtistInfo {
            id: browse_id.to_string(), name,
            thumbnail: if thumb.starts_with("http") { thumb } else { format!("https://img.youtube.com/vi/{}/hqdefault.jpg", browse_id) },
            subscribers: subs, description, top_songs, albums, singles, videos, live,
            featured_on, playlists_by_artist, fans_like,
        }));
    }

    // Try album/playlist
    let mut title = String::new();
    let mut thumb = String::new();
    let mut artist_name = String::new();
    let mut artist_id = String::new();
    let mut year = String::new();
    let mut owner = String::new();

    // Parse header — try different header formats
    let header = body.pointer("/header/musicDetailHeaderRenderer")
        .or_else(|| body.pointer("/header/musicResponsiveHeaderRenderer"))
        .or_else(|| body.pointer("/header/musicEditablePlaylistDetailHeaderRenderer/header/musicDetailHeaderRenderer"));

    if let Some(header) = header {
        title = header.pointer("/title/runs/0/text").and_then(|v| v.as_str())
            .or_else(|| header.pointer("/title/simpleText").and_then(|v| v.as_str()))
            .unwrap_or("").to_string();
        thumb = header.pointer("/thumbnail/croppedSquareThumbnailRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| header.pointer("/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str()).unwrap_or("").to_string();

        if let Some(runs) = header.pointer("/subtitle/runs").and_then(|r| r.as_array()) {
            for r in runs {
                if let Some(text) = r["text"].as_str() {
                    if text.contains("•") || (text.chars().any(|c| c.is_ascii_digit()) && !text.contains(':')) {
                        year = text.trim().to_string();
                    } else if r.pointer("/navigationEndpoint/browseEndpoint/browseId").and_then(|v| v.as_str()).is_some() {
                        artist_name = text.to_string();
                        artist_id = r.pointer("/navigationEndpoint/browseEndpoint/browseId").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    } else if owner.is_empty() {
                        owner = text.to_string();
                    }
                }
            }
        }
    }

    // Fallback: get title from multiple sources
    if title.is_empty() || title == "Playlist" {
        let tab_title = body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/title")
            .and_then(|v| v.as_str());
        let header_title = body.pointer("/header/musicDetailHeaderRenderer/title/runs/0/text")
            .and_then(|v| v.as_str());
        let responsive_title = body.pointer("/header/musicResponsiveHeaderRenderer/title/runs/0/text")
            .and_then(|v| v.as_str());
        title = tab_title.or(header_title).or(responsive_title).unwrap_or("").to_string();
    }

    // Fallback: get thumbnail from elsewhere
    if thumb.is_empty() || !thumb.starts_with("http") {
        thumb = body.pointer("/header/musicDetailHeaderRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| body.pointer("/microformat/microformatDataRenderer/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str()).unwrap_or("").to_string();
    }

    // Use recursive walker to find ALL tracks anywhere in the response
    let (mut tracks, walked_title) = find_playlist_tracks(&body);
    // Use walked title if we didn't get one from header
    if title.is_empty() || title == "Playlist" {
        if !walked_title.is_empty() { title = walked_title; }
    }
    // Last resort for title
    if title.is_empty() { title = "Playlist".to_string(); }

    // Try continuation from anywhere in the body
    if tracks.is_empty() {
        for tab_idx in 0..5 {
            let path = format!("/contents/singleColumnBrowseResultsRenderer/tabs/{}/tabRenderer/content/sectionListRenderer/contents", tab_idx);
            if let Some(contents) = body.pointer(&path).and_then(|c| c.as_array()) {
                for section in contents {
                    if let Some(pl) = section.get("musicPlaylistShelfRenderer") {
                        let ct = pl.pointer("/continuations/0/nextContinuationData/continuation")
                            .and_then(|v| v.as_str()).map(|s| s.to_string());
                        if let Some(token) = ct {
                            if let Ok(more) = load_continuation(&token).await {
                                tracks = more;
                                break;
                            }
                        }
                    }
                }
                if !tracks.is_empty() { break; }
            }
        }
    }

    // Last resort: continuation from the root
    if tracks.is_empty() {
        let cont_token = body.pointer("/onResponseReceivedEndpoints/0/appendContinuationItemsAction/continuationItems/0/continuationEndpoint/continuationCommand/token")
            .or_else(|| body.pointer("/continuationContents/musicPlaylistShelfContinuation/continuations/0/nextContinuationData/continuation"))
            .or_else(|| body.pointer("/continuationContents/musicShelfContinuation/continuations/0/nextContinuationData/continuation"))
            .and_then(|v| v.as_str()).map(|s| s.to_string());

        if let Some(token) = cont_token {
            if let Ok(more) = load_continuation(&token).await {
                tracks = more;
            }
        }
    }

    if !tracks.is_empty() {
        // Tag tracks with artist name if missing
        for t in &mut tracks {
            if t.artist.is_empty() || t.artist == "Unknown" {
                t.artist = artist_name.clone();
                let aid = artist_id.clone();
                t.artist_id = if aid.is_empty() { None } else { Some(aid) };
            }
        }
        // Use first track's thumbnail if playlist thumbnail is empty
        if thumb.is_empty() || !thumb.starts_with("http") {
            if let Some(first) = tracks.first() {
                thumb = first.thumbnail.clone();
            }
        }
        if !artist_name.is_empty() {
            return Ok(BrowseContent::Album(AlbumInfo {
                id: browse_id.to_string(), title, artist: artist_name, artist_id,
                thumbnail: if thumb.starts_with("http") { thumb } else { format!("https://img.youtube.com/vi/{}/hqdefault.jpg", browse_id) },
                year, tracks,
            }));
        } else {
            return Ok(BrowseContent::Playlist(PlaylistInfo {
                id: browse_id.to_string(), title,
                thumbnail: if thumb.starts_with("http") { thumb } else { format!("https://img.youtube.com/vi/{}/hqdefault.jpg", browse_id) },
                owner, track_count: tracks.len() as i64, tracks,
            }));
        }
    }

    Ok(BrowseContent::Unknown { id: browse_id.to_string(), title })
}

// ============================================================
// NEW: Metrolist-style typed API functions
// ============================================================

// Artist ID cache
static ARTIST_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn artist_cache() -> &'static Mutex<HashMap<String, String>> {
    ARTIST_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Find an artist's browse ID by name, using cache and InnerTube search
pub async fn find_artist_id(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    // Check cache
    if let Ok(cache) = artist_cache().lock() {
        if let Some(id) = cache.get(&lower) {
            return Some(id.clone());
        }
    }
    // Search for the artist
    if let Ok(results) = search_summary(name).await {
        for summary in &results.summaries {
            for item in &summary.items {
                if let YTItem::Artist(a) = item {
                    if a.title.to_lowercase().contains(&lower) {
                        if let Ok(mut cache) = artist_cache().lock() {
                            cache.insert(lower.clone(), a.id.clone());
                        }
                        return Some(a.id.clone());
                    }
                }
            }
        }
        // Fallback: check all items for artist_id-like fields
        for summary in &results.summaries {
            for item in &summary.items {
                let id = match item {
                    YTItem::Song(s) => s.artists.first().and_then(|a| a.id.clone()),
                    YTItem::Album(a) => a.artists.first().and_then(|a| a.id.clone()),
                    _ => None,
                };
                if let Some(id) = id {
                    if id.starts_with("UC") || id.starts_with("UUMO") {
                        if let Ok(mut cache) = artist_cache().lock() {
                            cache.insert(lower.clone(), id.clone());
                        }
                        return Some(id);
                    }
                }
            }
        }
    }
    // Try flat search as fallback
    if let Ok(items) = do_search(&json!({"query": name})).await {
        for r in &items {
            if let Some(ref aid) = r.artist_id {
                if aid.starts_with("UC") || aid.starts_with("UUMO") {
                    if let Ok(mut cache) = artist_cache().lock() {
                        cache.insert(lower.clone(), aid.clone());
                    }
                    return Some(aid.clone());
                }
            }
        }
    }
    // Try yt-dlp as last resort
    let yt_query = format!("ytsearch5:{} artist", name);
    if let Ok(yt_results) = crate::ytdlp::search_blocking(&yt_query, 5) {
        for r in &yt_results {
            if let Some(ref aid) = r.artist_id {
                if aid.starts_with("UC") || aid.starts_with("UUMO") {
                    if let Ok(mut cache) = artist_cache().lock() {
                        cache.insert(lower.clone(), aid.clone());
                    }
                    return Some(aid.clone());
                }
            }
        }
    }
    None
}

// Search filter params from Metrolist
fn search_params(filter: &str) -> Option<&'static str> {
    match filter {
        "songs" => Some("EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D"),
        "videos" => Some("EgWKAQIQAWoKEAkQChAFEAMQBA%3D%3D"),
        "albums" => Some("EgWKAQIYAWoKEAkQChAFEAMQBA%3D%3D"),
        "artists" => Some("EgWKAQIgAWoKEAkQChAFEAMQBA%3D%3D"),
        "featured_playlists" => Some("EgeKAQQoADgBagwQDhAKEAMQBRAJEAQ%3D"),
        "community_playlists" => Some("EgeKAQQoAEABagoQAxAEEAoQCRAF"),
        "playlists" => Some("EgeKAQQoAEABagoQAxAEEAoQCRAF"),
        _ => None,
    }
}

/// Search with categorized results — uses recursive tree walker
pub async fn search_summary(query: &str) -> Result<SearchSummaryPage, String> {
    let body = post("search", ytm_ctx(), json!({"query": query})).await?;

    // Extract ALL items using recursive tree walker (finds items anywhere in the JSON)
    let mut all_flat: Vec<YTItem> = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    // Walk the tree looking for musicResponsiveListItemRenderer, videoRenderer, channelRenderer
    fn walk_tree(val: &Value, results: &mut Vec<YTItem>, ids: &mut std::collections::HashSet<String>) {
        match val {
            Value::Object(map) => {
                if let Some(mrlr) = map.get("musicResponsiveListItemRenderer") {
                    if let Some(yt) = parse_ytm_entry_raw(mrlr).and_then(|r| ytitem_from_searchresult(r)) {
                        if ids.insert(yt.id().to_string()) { results.push(yt); }
                    }
                }
                if let Some(vr) = map.get("videoRenderer") {
                    if let Some(yt) = parse_web_entry(vr).and_then(|r| ytitem_from_searchresult(r)) {
                        if ids.insert(yt.id().to_string()) { results.push(yt); }
                    }
                }
                if let Some(cr) = map.get("channelRenderer") {
                    let ch_id = cr["channelId"].as_str().unwrap_or("").to_string();
                    if !ch_id.is_empty() && ids.insert(ch_id.clone()) {
                        let title = cr["title"]["runs"][0]["text"].as_str().unwrap_or("").to_string();
                        let thumb = cr["thumbnail"]["thumbnails"][0]["url"].as_str().unwrap_or("").to_string();
                        results.push(YTItem::Artist(ArtistItem {
                            id: ch_id, title,
                            thumbnail: if thumb.starts_with("http") { Some(thumb) } else { None },
                            subscriber_count: None, monthly_listeners: None,
                        }));
                    }
                }
                for (_, v) in map { walk_tree(v, results, ids); }
            }
            Value::Array(arr) => {
                for v in arr { walk_tree(v, results, ids); }
            }
            _ => {}
        }
    }

    walk_tree(&body, &mut all_flat, &mut seen_ids);

    // Fallback: try do_search with WEB client format
    if all_flat.is_empty() {
        if let Ok(body2) = post("search", web_ctx(), json!({"query": query})).await {
            walk_tree(&body2, &mut all_flat, &mut seen_ids);
        }
    }

    // If still empty, try direct videoRenderer parsing from itemSectionRenderer
    if all_flat.is_empty() {
        if let Ok(body2) = post("search", web_ctx(), json!({"query": query})).await {
            if let Some(contents) = body2.pointer("/contents/twoColumnSearchResultsRenderer/primaryContents/sectionListRenderer/contents").and_then(|c| c.as_array()) {
                for section in contents {
                    if let Some(items) = section.pointer("/itemSectionRenderer/contents").and_then(|c| c.as_array()) {
                        for item in items {
                            if let Some(vr) = item.get("videoRenderer") {
                                if let Some(yt) = parse_web_entry(vr).and_then(|r| ytitem_from_searchresult(r)) {
                                    if seen_ids.insert(yt.id().to_string()) { all_flat.push(yt); }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut class_ids = std::collections::HashSet::new();
    let mut top_result: Option<SearchSummary> = None;
    let mut cat_songs = Vec::new();
    let mut cat_albums = Vec::new();
    let mut cat_artists = Vec::new();
    let mut cat_videos = Vec::new();
    let mut cat_playlists = Vec::new();

    for item in &all_flat {
        if !class_ids.insert(item.id().to_string()) { continue; }
        match item {
            YTItem::Song(s) => {
                if s.id.len() == 11 { cat_songs.push(item.clone()); }
                else { cat_videos.push(item.clone()); }
            }
            YTItem::Album(_) => cat_albums.push(item.clone()),
            YTItem::Artist(a) => {
                // First artist item becomes "Top result" if none yet
                if top_result.is_none() {
                    top_result = Some(SearchSummary {
                        title: "Top result".into(),
                        items: vec![item.clone()],
                    });
                }
                cat_artists.push(item.clone());
            }
            YTItem::Playlist(_) => cat_playlists.push(item.clone()),
        }
    }

    let mut summaries = Vec::new();
    if let Some(tr) = top_result { summaries.push(tr); }
    if !cat_songs.is_empty() { summaries.push(SearchSummary { title: "Songs".into(), items: cat_songs.into_iter().take(5).collect() }); }
    if !cat_videos.is_empty() { summaries.push(SearchSummary { title: "Videos".into(), items: cat_videos.into_iter().take(5).collect() }); }
    if !cat_albums.is_empty() { summaries.push(SearchSummary { title: "Albums".into(), items: cat_albums.into_iter().take(5).collect() }); }
    if !cat_artists.is_empty() { summaries.push(SearchSummary { title: "Artists".into(), items: cat_artists.into_iter().take(5).collect() }); }
    if !cat_playlists.is_empty() { summaries.push(SearchSummary { title: "Playlists".into(), items: cat_playlists.into_iter().take(5).collect() }); }

    // "All Results" with everything (up to 50)
    let all_items: Vec<YTItem> = all_flat.into_iter().filter(|i| seen_ids.contains(i.id())).take(50).collect();
    if !all_items.is_empty() {
        summaries.push(SearchSummary { title: "All Results".into(), items: all_items });
    }
    summaries.sort_by_key(|s| match s.title.as_str() {
        "Top result" => 0, "Songs" => 1, "Videos" => 2, "Albums" => 3,
        "Artists" => 4, "Playlists" | "Community playlists" => 5,
        "Featured playlists" => 6, "Podcasts" => 7, "Episodes" => 8,
        "Profiles" => 9, _ => 10,
    });

    Ok(SearchSummaryPage { summaries })
}

/// Extract all items from a search response body using all available paths and parsers
async fn extract_all_search_items(body: &Value) -> Vec<YTItem> {
    let mut items: Vec<YTItem> = Vec::new();
    let mut ids = std::collections::HashSet::new();

    macro_rules! try_add {
        ($expr:expr) => {
            if let Some(yt) = $expr {
                if ids.insert(yt.id().to_string()) {
                    items.push(yt);
                }
            }
        };
    }

    let sections = body.pointer("/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .or_else(|| body.pointer("/contents/sectionListRenderer/contents"))
        .and_then(|c| c.as_array())
        .cloned()
        .unwrap_or_default();

    for section in &sections {
        if let Some(card) = section.get("musicCardShelfRenderer") {
            try_add!(parse_music_card(card));
            if let Some(contents) = card.pointer("/contents").and_then(|c| c.as_array()) {
                for item in contents {
                    try_add!(parse_ytm_entry(item).and_then(|r| ytitem_from_searchresult(r)));
                }
            }
        }
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if let Some(contents) = shelf.pointer("/contents").and_then(|c| c.as_array()) {
                for item in contents {
                    try_add!(parse_ytm_entry(item).and_then(|r| ytitem_from_searchresult(r)));
                }
            }
        }
        if let Some(isec) = section.get("itemSectionRenderer") {
            if let Some(contents) = isec.pointer("/contents").and_then(|c| c.as_array()) {
                for item in contents {
                    try_add!(parse_item_section_item(item));
                }
            }
        }
    }

    if items.is_empty() {
        let query = body.pointer("/contents").map(|_| String::new()).unwrap_or_default();
        if !query.is_empty() {
            if let Ok(body2) = post("search", web_ctx(), json!({})).await {
                if let Ok(fallback) = do_search_web(body2).await {
                    for entry in fallback {
                        if ids.insert(entry.id().to_string()) { items.push(entry); }
                    }
                }
            }
        }
    }
    items
}

fn parse_item_section_item(item: &Value) -> Option<YTItem> {
    if let Some(vr) = item.get("videoRenderer") {
        return parse_web_entry(vr).and_then(|r| ytitem_from_searchresult(r));
    }
    if let Some(cr) = item.get("channelRenderer") {
        let ch_id = cr["channelId"].as_str().unwrap_or("").to_string();
        if ch_id.is_empty() { return None; }
        let title = cr["title"]["runs"][0]["text"].as_str().unwrap_or("").to_string();
        let thumb = cr["thumbnail"]["thumbnails"][0]["url"].as_str().unwrap_or("").to_string();
        return Some(YTItem::Artist(ArtistItem {
            id: ch_id, title,
            thumbnail: if thumb.starts_with("http") { Some(thumb) } else { None },
            subscriber_count: None, monthly_listeners: None,
        }));
    }
    None
}

/// Search using WEB client format (twoColumnSearchResultsRenderer)
async fn do_search_web(body: Value) -> Result<Vec<YTItem>, String> {
    let mut items = Vec::new();
    let mut ids = std::collections::HashSet::new();

    if let Some(contents) = body.pointer("/contents/twoColumnSearchResultsRenderer/primaryContents/sectionListRenderer/contents").and_then(|c| c.as_array()) {
        for section in contents {
            if let Some(isec) = section.get("itemSectionRenderer") {
                if let Some(items_arr) = isec.pointer("/contents").and_then(|c| c.as_array()) {
                    for item in items_arr {
                        if let Some(vr) = item.get("videoRenderer") {
                            if let Some(entry) = parse_web_entry(vr).and_then(|r| ytitem_from_searchresult(r)) {
                                if ids.insert(entry.id().to_string()) { items.push(entry); }
                            }
                        }
                        if let Some(cr) = item.get("channelRenderer") {
                            let ch_id = cr["channelId"].as_str().unwrap_or("").to_string();
                            if !ch_id.is_empty() && ids.insert(ch_id.clone()) {
                                let title = cr["title"]["runs"][0]["text"].as_str().unwrap_or("").to_string();
                                let thumb = cr["thumbnail"]["thumbnails"][0]["url"].as_str().unwrap_or("").to_string();
                                items.push(YTItem::Artist(ArtistItem {
                                    id: ch_id, title,
                                    thumbnail: if thumb.starts_with("http") { Some(thumb) } else { None },
                                    subscriber_count: None, monthly_listeners: None,
                                }));
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(items)
}

fn group_items_by_type(items: &[YTItem]) -> Vec<SearchSummary> {
    let mut songs = Vec::new();
    let mut albums = Vec::new();
    let mut artists = Vec::new();
    let mut playlists = Vec::new();
    let mut videos = Vec::new();

    for item in items {
        match item {
            YTItem::Song(s) => {
                if s.id.len() == 11 { songs.push(item.clone()); }
                else { videos.push(item.clone()); }
            }
            YTItem::Album(_) => albums.push(item.clone()),
            YTItem::Artist(_) => artists.push(item.clone()),
            YTItem::Playlist(_) => playlists.push(item.clone()),
        }
    }

    let mut result = Vec::new();
    if !songs.is_empty() { result.push(SearchSummary { title: "Songs".into(), items: songs }); }
    if !videos.is_empty() { result.push(SearchSummary { title: "Videos".into(), items: videos }); }
    if !albums.is_empty() { result.push(SearchSummary { title: "Albums".into(), items: albums }); }
    if !artists.is_empty() { result.push(SearchSummary { title: "Artists".into(), items: artists }); }
    if !playlists.is_empty() { result.push(SearchSummary { title: "Playlists".into(), items: playlists }); }
    result
}

/// Convert a SearchResult to a YTItem based on ID prefix
fn ytitem_from_searchresult(r: SearchResult) -> Option<YTItem> {
    if r.id.starts_with("UC") || r.id.starts_with("UUMO") {
        Some(YTItem::Artist(ArtistItem {
            id: r.id, title: r.title, thumbnail: Some(r.thumbnail),
            subscriber_count: None, monthly_listeners: None,
        }))
    } else if r.id.starts_with("OLAK") || r.id.starts_with("MPRE") {
        let id = r.id;
        Some(YTItem::Album(AlbumItem {
            browse_id: id.clone(), playlist_id: id, title: r.title,
            artists: vec![Artist { name: r.artist, id: r.artist_id }],
            year: None, thumbnail: r.thumbnail,
        }))
    } else if r.id.starts_with("VL") || r.id.starts_with("RD") {
        Some(YTItem::Playlist(PlaylistItem {
            id: r.id, title: r.title,
            author: Some(Artist { name: r.artist, id: r.artist_id }),
            song_count_text: None, thumbnail: Some(r.thumbnail),
        }))
    } else {
        let artists = if r.artist_id.is_some() || !r.artist.is_empty() {
            vec![Artist { name: r.artist, id: r.artist_id }]
        } else { vec![] };
        Some(YTItem::Song(SongItem {
            id: r.id, title: r.title, artists,
            album: None, duration: r.duration, thumbnail: r.thumbnail,
        }))
    }
}

fn parse_music_card(card: &Value) -> Option<YTItem> {
    // Try to parse as a song/album/artist from the card
    if let Some(vr) = card.get("musicCardShelfRenderer") {
        let id = vr.pointer("/navigationEndpoint/watchEndpoint/videoId")
            .or_else(|| vr.pointer("/navigationEndpoint/browseEndpoint/browseId"))
            .and_then(|v| v.as_str())?;
        let title = vr.pointer("/title/runs/0/text").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let subtitle = vr.pointer("/subtitle/runs/0/text").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let thumb = vr.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
            .and_then(|v| v.as_str()).unwrap_or("").to_string();
        let artist_id = vr.pointer("/subtitle/runs/0/navigationEndpoint/browseEndpoint/browseId")
            .and_then(|v| v.as_str()).map(|s| s.to_string());

        if id.starts_with("UC") {
            return Some(YTItem::Artist(ArtistItem {
                id: id.to_string(), title, thumbnail: Some(thumb),
                subscriber_count: None, monthly_listeners: None,
            }));
        } else if id.starts_with("OLAK") || id.starts_with("MPRE") {
            return Some(YTItem::Album(AlbumItem {
                browse_id: id.to_string(), playlist_id: id.to_string(), title,
                artists: vec![Artist { name: subtitle, id: artist_id }],
                year: None, thumbnail: thumb,
            }));
        }
        return Some(YTItem::Song(SongItem {
            id: id.to_string(), title,
            artists: vec![Artist { name: subtitle, id: artist_id }],
            album: None, duration: 0, thumbnail: thumb,
        }));
    }
    None
}

/// Filtered search with continuation (like Metrolist's search())
pub async fn search_filtered(query: &str, filter: &str) -> Result<SearchResultPage, String> {
    let params = search_params(filter);
    let mut extra = json!({"query": query});
    if let Some(p) = params {
        extra["params"] = json!(p);
    }
    let body = post("search", ytm_ctx(), extra).await?;
    parse_search_response(&body)
}

/// Search continuation (load more results)
pub async fn search_continuation(continuation: &str) -> Result<SearchResultPage, String> {
    let body = post("search", ytm_ctx(), json!({"continuation": continuation})).await?;

    let continuation_contents = body.get("continuationContents")
        .or_else(|| body.get("onResponseReceivedEndpoints"))
        .and_then(|c| c.as_object())
        .and_then(|_| Some(body.clone()));

    match continuation_contents {
        Some(ref _body) => {
            let items = body.pointer("/continuationContents/musicShelfContinuation/contents")
                .or_else(|| body.pointer("/onResponseReceivedEndpoints/0/appendContinuationItemsAction/continuationItems"))
                .and_then(|c| c.as_array())
                .map(|arr| {
                    arr.iter().filter_map(|item| {
                        let r = item.get("musicResponsiveListItemRenderer")
                            .or_else(|| item.get("musicResponsiveListItemRenderer"))
                            .and_then(|_| parse_ytm_entry(item));
                        r.and_then(|r| ytitem_from_searchresult(r))
                    }).collect::<Vec<_>>()
                }).unwrap_or_default();

            let next_cont = body.pointer("/continuationContents/musicShelfContinuation/continuations/0/nextContinuationData/continuation")
                .or_else(|| body.pointer("/onResponseReceivedEndpoints/0/appendContinuationItemsAction/continuationItems/0/continuationEndpoint/continuationCommand/token"))
                .and_then(|v| v.as_str()).map(|s| s.to_string());

            Ok(SearchResultPage { items, continuation: next_cont })
        }
        None => Ok(SearchResultPage { items: vec![], continuation: None }),
    }
}

fn parse_search_response(body: &Value) -> Result<SearchResultPage, String> {
    let mut items = Vec::new();
    let mut continuation = None;

    let sections = body.pointer("/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .or_else(|| body.pointer("/contents/sectionListRenderer/contents"))
        .and_then(|c| c.as_array());

    if let Some(sections) = sections {
        for section in sections {
            // musicShelfRenderer
            if let Some(shelf) = section.get("musicShelfRenderer") {
                if let Some(contents) = shelf.pointer("/contents").and_then(|c| c.as_array()) {
                    for item in contents {
                        if let Some(entry) = parse_ytm_entry(item).and_then(|r| ytitem_from_searchresult(r)) {
                            items.push(entry);
                        }
                    }
                }
                if continuation.is_none() {
                    continuation = shelf.pointer("/continuations/0/nextContinuationData/continuation")
                        .and_then(|v| v.as_str()).map(|s| s.to_string());
                }
            }
            // itemSectionRenderer (WEB format)
            if let Some(sec) = section.get("itemSectionRenderer") {
                if let Some(contents) = sec.pointer("/contents").and_then(|c| c.as_array()) {
                    for item in contents {
                        if let Some(vr) = item.get("videoRenderer") {
                            if let Some(entry) = parse_web_entry(vr) {
                                if let Some(yt) = ytitem_from_searchresult(entry) {
                                    items.push(yt);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(SearchResultPage { items, continuation })
}

/// Full artist page with all sections
pub async fn artist_page(browse_id: &str) -> Result<ArtistPage, String> {
    let body = post("browse", ytm_ctx(), json!({"browseId": browse_id})).await?;

    if body.get("error").is_some() {
        return Err(body["error"]["message"].as_str().unwrap_or("error").to_string());
    }

    let sections_list = body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .or_else(|| body.pointer("/contents/sectionListRenderer/contents"))
        .and_then(|c| c.as_array())
        .cloned()
        .unwrap_or_default();

    // Parse artist info
    let header = body.pointer("/header/musicImmersiveHeaderRenderer")
        .or_else(|| body.pointer("/header/musicVisualHeaderRenderer"))
        .or_else(|| body.pointer("/header/musicHeaderRenderer"));

    let title = header.and_then(|h| h.pointer("/title/runs/0/text").and_then(|v| v.as_str())).unwrap_or("Artist").to_string();
    let thumb = header.and_then(|h| {
        h.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| h.pointer("/foregroundThumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str())
    }).unwrap_or("").to_string();

    let subscriber_count = header.and_then(|h| {
        h.pointer("/subscriptionButton/subscribeButtonRenderer/subscriberCountWithSubscribeText/runs/0/text")
            .or_else(|| h.pointer("/subscriptionButton/subscribeButtonRenderer/longSubscriberCountText/runs/0/text"))
            .or_else(|| h.pointer("/subscriptionButton2/subscribeButtonRenderer/subscriberCountWithSubscribeText/runs/0/text"))
            .and_then(|v| v.as_str())
    }).map(|s| s.to_string());

    let monthly_listeners = header.and_then(|h| {
        h.pointer("/monthlyListenerCount/runs/0/text").and_then(|v| v.as_str())
    }).map(|s| s.to_string()).or_else(|| subscriber_count.clone()).clone();

    let description = body.pointer("/contents/sectionListRenderer/contents")
        .and_then(|c| c.as_array())
        .and_then(|sections| {
            sections.iter().find(|s| s.get("musicDescriptionShelfRenderer").is_some())
        })
        .and_then(|s| s.pointer("/musicDescriptionShelfRenderer/description/runs"))
        .and_then(|r| r.as_array())
        .map(|runs| {
            runs.iter().filter_map(|r| r["text"].as_str()).collect::<Vec<_>>().join("")
        });

    let artist = ArtistItem {
        id: browse_id.to_string(), title,
        thumbnail: if thumb.starts_with("http") { Some(thumb) } else { None },
        subscriber_count: subscriber_count.clone(), monthly_listeners,
    };

    // Parse sections
    let mut artist_sections = Vec::new();

    for section in &sections_list {
        let result = if let Some(shelf) = section.get("musicShelfRenderer") {
            let shelf_title = shelf.pointer("/title/runs/0/text").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if shelf_title.is_empty() { continue; }
            let items: Vec<YTItem> = shelf.pointer("/contents").and_then(|c| c.as_array())
                .map(|arr| arr.iter().filter_map(|item| parse_ytm_entry(item).and_then(|r| ytitem_from_searchresult(r))).collect())
                .unwrap_or_default();
            if items.is_empty() { continue; }
            let more = shelf.pointer("/title/runs/0/navigationEndpoint/browseEndpoint/browseId")
                .and_then(|v| v.as_str()).map(|s| s.to_string());
            Some(ArtistSection { title: shelf_title, items, more_endpoint: more })
        } else if let Some(carousel) = section.get("musicCarouselShelfRenderer") {
            let car_title = carousel.pointer("/header/musicCarouselShelfBasicHeaderRenderer/title/runs/0/text")
                .and_then(|v| v.as_str()).unwrap_or("").to_string();
            if car_title.is_empty() { continue; }
            let items: Vec<YTItem> = carousel.pointer("/contents").and_then(|c| c.as_array())
                .map(|arr| arr.iter().filter_map(|item| {
                    parse_carousel_entry(item).and_then(|r| ytitem_from_searchresult(r))
                }).collect())
                .unwrap_or_default();
            if items.is_empty() { continue; }
            let more = carousel.pointer("/header/musicCarouselShelfBasicHeaderRenderer/moreContentButton/buttonRenderer/navigationEndpoint/browseEndpoint/browseId")
                .and_then(|v| v.as_str()).map(|s| s.to_string());
            Some(ArtistSection { title: car_title, items, more_endpoint: more })
        } else {
            None
        };

        if let Some(s) = result {
            artist_sections.push(s);
        }
    }

    Ok(ArtistPage {
        artist,
        sections: artist_sections,
        description,
        subscriber_count,
    })
}

/// Album page with tracks
pub async fn album_page(browse_id: &str) -> Result<AlbumPage, String> {
    let body = post("browse", ytm_ctx(), json!({"browseId": browse_id})).await?;

    if body.get("error").is_some() {
        // Fallback to yt-dlp playlist fetch
        let yt_url = format!("https://music.youtube.com/playlist?list={}", browse_id);
        if let Ok(tracks) = crate::ytdlp::get_playlist_tracks_blocking(&yt_url) {
            let songs: Vec<SongItem> = tracks.into_iter().map(|r| SongItem {
                id: r.id, title: r.title,
                artists: vec![Artist { name: r.artist, id: r.artist_id }],
                album: None, duration: r.duration, thumbnail: r.thumbnail,
            }).collect();
            return Ok(AlbumPage {
                album: AlbumItem {
                    browse_id: browse_id.to_string(), playlist_id: browse_id.to_string(),
                    title: "Album".to_string(), artists: vec![], year: None,
                    thumbnail: songs.first().map(|s| s.thumbnail.clone()).unwrap_or_default(),
                },
                songs, other_versions: vec![],
            });
        }
        return Err("Album not found".to_string());
    }

    let playlist_id = body.pointer("/microformat/microformatDataRenderer/urlCanonical")
        .and_then(|v| v.as_str()).and_then(|s| s.split('=').last()).unwrap_or(browse_id);

    let header = body.pointer("/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer")
        .or_else(|| body.pointer("/header/musicDetailHeaderRenderer"));

    let album_title = header.and_then(|h| h.pointer("/title/runs/0/text").and_then(|v| v.as_str()))
        .or_else(|| header.and_then(|h| h.pointer("/title/simpleText").and_then(|v| v.as_str())))
        .unwrap_or("Album").to_string();

    let album_thumb = header.and_then(|h| {
        h.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| h.pointer("/croppedSquareThumbnailRenderer/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str())
    }).unwrap_or("").to_string();

    let artists: Vec<Artist> = header.and_then(|h| {
        let runs = h.pointer("/straplineTextOne/runs").and_then(|r| r.as_array())
            .or_else(|| h.pointer("/subtitle/runs").and_then(|r| r.as_array()))?;
        Some(runs.iter().filter_map(|r| {
            let name = r["text"].as_str()?;
            if name.contains("•") || name.chars().any(|c| c.is_ascii_digit()) { return None; }
            let id = r.pointer("/navigationEndpoint/browseEndpoint/browseId").and_then(|v| v.as_str()).map(|s| s.to_string());
            Some(Artist { name: name.to_string(), id })
        }).collect::<Vec<_>>())
    }).unwrap_or_default();

    let year = header.and_then(|h| {
        h.pointer("/subtitle/runs").and_then(|r| r.as_array())
            .and_then(|runs| runs.last().and_then(|r| r["text"].as_str()))
            .and_then(|s| s.split_whitespace().last().and_then(|y| y.parse::<i64>().ok()))
    });

    // Parse tracks
    let mut songs = Vec::new();
    let tracks_section = body.pointer("/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicPlaylistShelfRenderer/contents")
        .or_else(|| body.pointer("/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicShelfRenderer/contents"))
        .or_else(|| body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicShelfRenderer/contents"))
        .or_else(|| body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicPlaylistShelfRenderer/contents"))
        .and_then(|c| c.as_array());

    if let Some(tracks) = tracks_section {
        for item in tracks {
            if let Some(entry) = parse_ytm_entry(item) {
                let si = SongItem {
                    id: entry.id, title: entry.title,
                    artists: vec![Artist { name: entry.artist, id: entry.artist_id }],
                    album: Some(Album { name: album_title.clone(), id: browse_id.to_string() }),
                    duration: entry.duration, thumbnail: entry.thumbnail,
                };
                songs.push(si);
            }
        }
    }

    // Try continuation for more tracks
    if songs.is_empty() {
        if let Ok(yt_tracks) = crate::ytdlp::get_playlist_tracks_blocking(&format!("https://music.youtube.com/playlist?list={}", browse_id)) {
            songs = yt_tracks.into_iter().map(|r| SongItem {
                id: r.id, title: r.title,
                artists: vec![Artist { name: r.artist, id: r.artist_id }],
                album: None, duration: r.duration, thumbnail: r.thumbnail,
            }).collect();
        }
    }

    Ok(AlbumPage {
        album: AlbumItem {
            browse_id: browse_id.to_string(), playlist_id: playlist_id.to_string(),
            title: album_title, artists, year, thumbnail: album_thumb,
        },
        songs,
        other_versions: vec![],
    })
}

/// Playlist page with tracks
pub async fn playlist_page(playlist_id: &str) -> Result<PlaylistPage, String> {
    let body = post("browse", ytm_ctx(), json!({"browseId": format!("VL{}", playlist_id)})).await?;

    if body.get("error").is_some() {
        return Err("Playlist not found".to_string());
    }

    let header = body.pointer("/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer")
        .or_else(|| body.pointer("/header/musicDetailHeaderRenderer"))
        .or_else(|| body.pointer("/header/musicHeaderRenderer"));

    let title = header.and_then(|h| h.pointer("/title/runs/0/text").and_then(|v| v.as_str()))
        .or_else(|| body.pointer("/header/musicHeaderRenderer/title/runs/0/text").and_then(|v| v.as_str()))
        .unwrap_or("Playlist").to_string();

    let thumb = header.and_then(|h| {
        h.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails/0/url")
            .or_else(|| h.pointer("/croppedSquareThumbnailRenderer/thumbnail/thumbnails/0/url"))
            .and_then(|v| v.as_str())
    }).unwrap_or_default().to_string();

    let author = header.and_then(|h| {
        h.pointer("/straplineTextOne/runs/0").map(|r| {
            Artist {
                name: r["text"].as_str().unwrap_or("").to_string(),
                id: r.pointer("/navigationEndpoint/browseEndpoint/browseId").and_then(|v| v.as_str()).map(|s| s.to_string()),
            }
        }).filter(|a| !a.name.is_empty())
    });

    let song_count = header.and_then(|h| {
        h.pointer("/secondSubtitle/runs").and_then(|r| r.as_array())
            .and_then(|runs| runs.iter().find(|r| r["text"].as_str().map_or(false, |t| t.contains(|c: char| c.is_ascii_digit()))))
            .and_then(|r| r["text"].as_str())
    }).map(|s| s.to_string());

    // Parse songs
    let mut songs = Vec::new();
    let mut continuation = None;

    let shelf = body.pointer("/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicPlaylistShelfRenderer")
        .or_else(|| body.pointer("/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicShelfRenderer"))
        .or_else(|| body.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicPlaylistShelfRenderer"));

    if let Some(shelf) = shelf {
        if let Some(contents) = shelf.pointer("/contents").and_then(|c| c.as_array()) {
            for item in contents {
                if let Some(entry) = parse_ytm_entry(item) {
                    songs.push(SongItem {
                        id: entry.id, title: entry.title,
                        artists: vec![Artist { name: entry.artist, id: entry.artist_id }],
                        album: None, duration: entry.duration, thumbnail: entry.thumbnail,
                    });
                }
            }
        }
        continuation = shelf.pointer("/continuations/0/nextContinuationData/continuation")
            .and_then(|v| v.as_str()).map(|s| s.to_string());
    }

    // Load continuation tracks
    if let Some(token) = continuation.clone() {
        if let Ok(more) = load_continuation(&token).await {
            for entry in more {
                songs.push(SongItem {
                    id: entry.id, title: entry.title,
                    artists: vec![Artist { name: entry.artist, id: entry.artist_id }],
                    album: None, duration: entry.duration, thumbnail: entry.thumbnail,
                });
            }
        }
    }

    // Fallback to yt-dlp
    if songs.is_empty() {
        if let Ok(yt_tracks) = crate::ytdlp::get_playlist_tracks_blocking(&format!("https://music.youtube.com/playlist?list={}", playlist_id)) {
            songs = yt_tracks.into_iter().map(|r| SongItem {
                id: r.id, title: r.title,
                artists: vec![Artist { name: r.artist, id: r.artist_id }],
                album: None, duration: r.duration, thumbnail: r.thumbnail,
            }).collect();
        }
    }

    Ok(PlaylistPage {
        playlist: PlaylistItem {
            id: playlist_id.to_string(), title,
            author, song_count_text: song_count,
            thumbnail: if thumb.is_empty() && !songs.is_empty() { Some(songs[0].thumbnail.clone()) } else { Some(thumb) },
        },
        songs,
        continuation: None,
    })
}
