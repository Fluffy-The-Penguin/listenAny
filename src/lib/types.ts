export interface SearchResult {
  id: string;
  title: string;
  artist: string;
  artist_id: string | null;
  duration: number;
  thumbnail: string;
  url: string;
}

export interface Song {
  id: string;
  title: string;
  artist: string;
  artist_id?: string;
  duration: number;
  thumbnail: string;
  url: string;
  local_path: string | null;
}

export interface AudioStream {
  url: string;
  title: string;
  artist: string;
  duration: number;
  thumbnail: string;
  ext: string;
}

export interface Playlist {
  id: number;
  name: string;
  songs: Song[];
  created_at: string;
}

export interface BrowseSection {
  title: string;
  items: SearchResult[];
}

export interface ArtistInfo {
  id: string;
  name: string;
  thumbnail: string;
  subscribers: string;
  description: string;
  top_songs: SearchResult[];
  albums: BrowseSection[];
  singles: SearchResult[];
  videos: SearchResult[];
  live: SearchResult[];
  featured_on: BrowseSection[];
  playlists_by_artist: BrowseSection[];
  fans_like: SearchResult[];
}

export interface AlbumInfo {
  id: string;
  title: string;
  artist: string;
  artist_id: string;
  thumbnail: string;
  year: string;
  tracks: SearchResult[];
}

export interface PlaylistInfo {
  id: string;
  title: string;
  thumbnail: string;
  owner: string;
  track_count: number;
  tracks: SearchResult[];
}

export type BrowseContent =
  | { type: "Artist"; id: string; name: string; thumbnail: string; subscribers: string; description: string; top_songs: SearchResult[]; albums: BrowseSection[]; singles: SearchResult[]; videos: SearchResult[]; live: SearchResult[]; featured_on: BrowseSection[]; playlists_by_artist: BrowseSection[]; fans_like: SearchResult[] }
  | { type: "Album"; id: string; title: string; artist: string; artist_id: string; thumbnail: string; year: string; tracks: SearchResult[] }
  | { type: "Playlist"; id: string; title: string; thumbnail: string; owner: string; track_count: number; tracks: SearchResult[] };

export interface SearchResults {
  sections: BrowseSection[];
  all: SearchResult[];
}

// --- New YTItem types (Metrolist-style) ---

export interface Artist {
  name: string;
  id: string | null;
}

export interface Album {
  name: string;
  id: string;
}

export interface SongItem {
  type: "Song";
  id: string;
  title: string;
  artists: Artist[];
  album: Album | null;
  duration: number;
  thumbnail: string;
}

export interface AlbumItem {
  type: "Album";
  browse_id: string;
  playlist_id: string;
  title: string;
  artists: Artist[];
  year: number | null;
  thumbnail: string;
}

export interface ArtistItem2 {
  type: "Artist";
  id: string;
  title: string;
  thumbnail: string | null;
  subscriber_count: string | null;
  monthly_listeners: string | null;
}

export interface PlaylistItem2 {
  type: "Playlist";
  id: string;
  title: string;
  author: Artist | null;
  song_count_text: string | null;
  thumbnail: string | null;
}

export type YTItem = SongItem | AlbumItem | ArtistItem2 | PlaylistItem2;

// --- Search types ---

export interface SearchSummary {
  title: string;
  items: YTItem[];
}

export interface SearchSummaryPage {
  summaries: SearchSummary[];
}

export interface SearchResultPage2 {
  items: YTItem[];
  continuation: string | null;
}

// --- Artist page ---

export interface ArtistSection {
  title: string;
  items: YTItem[];
  more_endpoint: string | null;
}

export interface ArtistPage {
  artist: ArtistItem2;
  sections: ArtistSection[];
  description: string | null;
  subscriber_count: string | null;
}

// --- Album page ---

export interface AlbumPage {
  album: AlbumItem;
  songs: SongItem[];
  other_versions: AlbumItem[];
}

// --- Playlist page ---

export interface PlaylistPage {
  playlist: PlaylistItem2;
  songs: SongItem[];
  continuation: string | null;
}

export type View = "home" | "search" | "favorites" | "library" | "playlist" | "settings" | "browse";
export type RepeatMode = "none" | "all" | "one";
