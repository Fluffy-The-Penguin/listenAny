use crate::innertube;
use crate::models::{AlbumPage, ArtistPage, AudioStream, BrowseContent, BrowseSection, Playlist, PlaylistPage, SearchResult, SearchResultPage, SearchResults, SearchSummaryPage, Song};
use crate::storage::Database;
use crate::ytdlp;
use tauri::State;

#[tauri::command]
pub async fn search_songs(query: String) -> Result<Vec<SearchResult>, String> {
    // Always returns ALL results, filtering happens on frontend
    let res = innertube::search_all(&query).await?;
    Ok(res.all)
}

#[tauri::command]
pub async fn search_all(query: String) -> Result<SearchResults, String> {
    innertube::search_all(&query).await
}

#[tauri::command]
pub async fn search_summary(query: String) -> Result<SearchSummaryPage, String> {
    innertube::search_summary(&query).await
}

#[tauri::command]
pub async fn search_filtered(query: String, filter: String) -> Result<SearchResultPage, String> {
    innertube::search_filtered(&query, &filter).await
}

#[tauri::command]
pub async fn search_continuation(continuation: String) -> Result<SearchResultPage, String> {
    innertube::search_continuation(&continuation).await
}

#[tauri::command]
pub async fn find_artist_id(name: String) -> Result<Option<String>, String> {
    Ok(innertube::find_artist_id(&name).await)
}

#[tauri::command]
pub async fn artist_page(browse_id: String) -> Result<ArtistPage, String> {
    innertube::artist_page(&browse_id).await
}

#[tauri::command]
pub async fn album_page(browse_id: String) -> Result<AlbumPage, String> {
    innertube::album_page(&browse_id).await
}

#[tauri::command]
pub async fn playlist_page(playlist_id: String) -> Result<PlaylistPage, String> {
    innertube::playlist_page(&playlist_id).await
}

#[tauri::command]
pub async fn browse_home() -> Result<Vec<BrowseSection>, String> {
    innertube::browse_mood("home").await
}

#[tauri::command]
pub async fn browse_by_id(browse_id: String) -> Result<BrowseContent, String> {
    innertube::browse_by_id(&browse_id).await
}

#[tauri::command]
pub async fn get_audio_stream(video_id: String) -> Result<AudioStream, String> {
    match innertube::get_stream(&video_id).await {
        Ok(stream) => Ok(stream),
        Err(e) => {
            log::warn!("InnerTube failed, falling back to yt-dlp: {}", e);
            tokio::task::spawn_blocking(move || ytdlp::get_audio_stream_blocking(&video_id))
                .await
                .map_err(|e| format!("Task failed: {}", e))?
        }
    }
}

#[tauri::command]
pub async fn download_song(video_id: String, output_dir: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || ytdlp::download_audio_blocking(&video_id, &output_dir))
        .await
        .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub fn search_history_get(db: State<Database>) -> Result<Vec<String>, String> {
    db.get_search_history().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_history_push(query: String, db: State<Database>) -> Result<(), String> {
    db.push_search_history(&query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_history_clear(db: State<Database>) -> Result<(), String> {
    db.clear_search_history().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_playlists(db: State<Database>) -> Result<Vec<Playlist>, String> {
    db.get_playlists().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_playlist(name: String, db: State<Database>) -> Result<Playlist, String> {
    db.create_playlist(&name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_playlist(id: i64, db: State<Database>) -> Result<(), String> {
    db.delete_playlist(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_to_playlist(playlist_id: i64, song: Song, db: State<Database>) -> Result<(), String> {
    db.add_song_to_playlist(playlist_id, &song).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_from_playlist(playlist_id: i64, video_id: String, db: State<Database>) -> Result<(), String> {
    db.remove_song_from_playlist(playlist_id, &video_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_favorites(db: State<Database>) -> Result<Vec<Song>, String> {
    db.get_favorites().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_favorite(song: Song, db: State<Database>) -> Result<(), String> {
    db.add_favorite(&song).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_favorite(video_id: String, db: State<Database>) -> Result<(), String> {
    db.remove_favorite(&video_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_queue(songs: Vec<Song>, db: State<Database>) -> Result<(), String> {
    db.save_queue(&songs).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_queue(db: State<Database>) -> Result<Vec<Song>, String> {
    db.load_queue().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_setting(key: String, db: State<Database>) -> Result<Option<String>, String> {
    db.get_setting(&key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_setting(key: String, value: String, db: State<Database>) -> Result<(), String> {
    db.set_setting(&key, &value).map_err(|e| e.to_string())
}
