import { invoke } from "@tauri-apps/api/core";
import type { BrowseContent, SearchResult, AudioStream, Song, Playlist, BrowseSection, SearchResults, SearchSummaryPage, SearchResultPage2, ArtistPage, AlbumPage, PlaylistPage as PlaylistPageT } from "./types";



export async function searchAll(query: string): Promise<SearchResults> {
  return invoke("search_all", { query });
}

export async function searchSongs(query: string): Promise<SearchResult[]> {
  return invoke("search_songs", { query });
}

export async function searchSummary(query: string): Promise<SearchSummaryPage> {
  return invoke("search_summary", { query });
}

export async function searchFiltered(query: string, filter: string): Promise<SearchResultPage2> {
  return invoke("search_filtered", { query, filter });
}

export async function searchContinuation(continuation: string): Promise<SearchResultPage2> {
  return invoke("search_continuation", { continuation });
}

export async function findArtistId(name: string): Promise<string | null> {
  return invoke("find_artist_id", { name });
}

export async function artistPage(browseId: string): Promise<ArtistPage> {
  return invoke("artist_page", { browseId });
}

export async function albumPage(browseId: string): Promise<AlbumPage> {
  return invoke("album_page", { browseId });
}

export async function playlistPage(playlistId: string): Promise<PlaylistPageT> {
  return invoke("playlist_page", { playlistId });
}

export async function searchHistoryGet(): Promise<string[]> {
  return invoke("search_history_get");
}

export async function searchHistoryPush(query: string): Promise<void> {
  return invoke("search_history_push", { query });
}

export async function searchHistoryClear(): Promise<void> {
  return invoke("search_history_clear");
}

export async function browseHome(): Promise<BrowseSection[]> {
  return invoke("browse_home");
}

export async function browseById(browseId: string): Promise<BrowseContent> {
  return invoke("browse_by_id", { browseId });
}

export async function getAudioStream(videoId: string): Promise<AudioStream> {
  return invoke("get_audio_stream", { videoId });
}

export async function downloadSong(videoId: string, outputDir: string): Promise<string> {
  return invoke("download_song", { videoId, outputDir });
}

export async function getPlaylists(): Promise<Playlist[]> {
  return invoke("get_playlists");
}

export async function createPlaylist(name: string): Promise<Playlist> {
  return invoke("create_playlist", { name });
}

export async function deletePlaylist(id: number): Promise<void> {
  return invoke("delete_playlist", { id });
}

export async function addToPlaylist(playlistId: number, song: Song): Promise<void> {
  return invoke("add_to_playlist", { playlistId, song });
}

export async function removeFromPlaylist(playlistId: number, videoId: string): Promise<void> {
  return invoke("remove_from_playlist", { playlistId, videoId });
}

export async function getFavorites(): Promise<Song[]> {
  return invoke("get_favorites");
}

export async function addFavorite(song: Song): Promise<void> {
  return invoke("add_favorite", { song });
}

export async function removeFavorite(videoId: string): Promise<void> {
  return invoke("remove_favorite", { videoId });
}

export async function saveQueue(songs: Song[]): Promise<void> {
  return invoke("save_queue", { songs });
}

export async function loadQueue(): Promise<Song[]> {
  return invoke("load_queue");
}

export async function getSetting(key: string): Promise<string | null> {
  return invoke("get_setting", { key });
}

export async function setSetting(key: string, value: string): Promise<void> {
  return invoke("set_setting", { key, value });
}
