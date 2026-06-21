use serde::{Deserialize, Serialize};

// --- Core types ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub artist_id: Option<String>,
    pub duration: i64,
    pub thumbnail: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub artist_id: Option<String>,
    pub duration: i64,
    pub thumbnail: String,
    pub url: String,
    pub local_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioStream {
    pub url: String,
    pub title: String,
    pub artist: String,
    pub duration: i64,
    pub thumbnail: String,
    pub ext: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub songs: Vec<Song>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowseSection {
    pub title: String,
    pub items: Vec<SearchResult>,
}

// --- YTItem types (Metrolist-style) ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub name: String,
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub name: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongItem {
    pub id: String,
    pub title: String,
    pub artists: Vec<Artist>,
    pub album: Option<Album>,
    pub duration: i64,
    pub thumbnail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumItem {
    pub browse_id: String,
    pub playlist_id: String,
    pub title: String,
    pub artists: Vec<Artist>,
    pub year: Option<i64>,
    pub thumbnail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistItem {
    pub id: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub subscriber_count: Option<String>,
    pub monthly_listeners: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub id: String,
    pub title: String,
    pub author: Option<Artist>,
    pub song_count_text: Option<String>,
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum YTItem {
    Song(SongItem),
    Album(AlbumItem),
    Artist(ArtistItem),
    Playlist(PlaylistItem),
}

impl YTItem {
    pub fn id(&self) -> &str {
        match self {
            YTItem::Song(s) => &s.id,
            YTItem::Album(a) => &a.browse_id,
            YTItem::Artist(a) => &a.id,
            YTItem::Playlist(p) => &p.id,
        }
    }
}

// --- Search types ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSummary {
    pub title: String,
    pub items: Vec<YTItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSummaryPage {
    pub summaries: Vec<SearchSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResultPage {
    pub items: Vec<YTItem>,
    pub continuation: Option<String>,
}

// --- Artist page types ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistSection {
    pub title: String,
    pub items: Vec<YTItem>,
    pub more_endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistPage {
    pub artist: ArtistItem,
    pub sections: Vec<ArtistSection>,
    pub description: Option<String>,
    pub subscriber_count: Option<String>,
}

// --- Album page ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumPage {
    pub album: AlbumItem,
    pub songs: Vec<SongItem>,
    pub other_versions: Vec<AlbumItem>,
}

// --- Playlist page ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistPage {
    pub playlist: PlaylistItem,
    pub songs: Vec<SongItem>,
    pub continuation: Option<String>,
}

// --- Legacy browse content (kept for backward compat) ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistInfo {
    pub id: String,
    pub name: String,
    pub thumbnail: String,
    pub subscribers: String,
    pub description: String,
    pub top_songs: Vec<SearchResult>,
    pub albums: Vec<BrowseSection>,
    pub singles: Vec<SearchResult>,
    pub videos: Vec<SearchResult>,
    pub live: Vec<SearchResult>,
    pub featured_on: Vec<BrowseSection>,
    pub playlists_by_artist: Vec<BrowseSection>,
    pub fans_like: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumInfo {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub artist_id: String,
    pub thumbnail: String,
    pub year: String,
    pub tracks: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistInfo {
    pub id: String,
    pub title: String,
    pub thumbnail: String,
    pub owner: String,
    pub track_count: i64,
    pub tracks: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BrowseContent {
    Artist(ArtistInfo),
    Album(AlbumInfo),
    Playlist(PlaylistInfo),
    Unknown { id: String, title: String },
}

// --- SearchResults (flattened for legacy) ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub sections: Vec<BrowseSection>,
    pub all: Vec<SearchResult>,
}
