import { writable, derived, get } from "svelte/store";
import type { Song, Playlist, View, AudioStream } from "./types";

export const currentView = writable<View>("home");
export const searchQuery = writable("");
export const selectedPlaylistId = writable<number | null>(null);
export const showNowPlaying = writable(false);

export const playerState = writable<{
  song: Song | null;
  stream: AudioStream | null;
  isPlaying: boolean;
  loading: boolean;
  currentTime: number;
  duration: number;
  volume: number;
}>({
  song: null, stream: null, isPlaying: false, loading: false, currentTime: 0, duration: 0, volume: 1.0,
});

export const queue = writable<Song[]>([]);
export const queueIndex = writable<number>(-1);
export const playlists = writable<Playlist[]>([]);
export const favorites = writable<Song[]>([]);
export const shuffle = writable(false);
export const repeat = writable<"none" | "all" | "one">("none");

export const currentSong = derived([queue, queueIndex], ([$queue, $queueIndex]) => {
  if ($queueIndex >= 0 && $queueIndex < $queue.length) return $queue[$queueIndex];
  return null;
});

export const playRequest = writable<Song | null>(null);
export const currentBrowseId = writable<string | null>(null);

// Navigation history stack
type NavEntry = { view: View; browseId: string | null; playlistId: number | null };
const history = writable<NavEntry[]>([]);

export function pushNav(view: View, browseId: string | null = null, playlistId: number | null = null) {
  history.update(h => [...h, { view: get(currentView), browseId: get(currentBrowseId), playlistId: get(selectedPlaylistId) }]);
  currentView.set(view);
  if (browseId !== null) currentBrowseId.set(browseId);
  if (playlistId !== undefined) selectedPlaylistId.set(playlistId);
}

export function popNav() {
  const h = get(history);
  if (h.length === 0) { currentView.set("home"); currentBrowseId.set(null); selectedPlaylistId.set(null); return; }
  const prev = h[h.length - 1];
  history.update(h => h.slice(0, -1));
  currentView.set(prev.view);
  if (prev.browseId) currentBrowseId.set(prev.browseId);
  if (prev.playlistId !== null) selectedPlaylistId.set(prev.playlistId);
  else selectedPlaylistId.set(null);
}

// Load favorites from DB
export async function loadFavorites() {
  const { getFavorites } = await import("./api");
  try { favorites.set(await getFavorites()); } catch {}
}
