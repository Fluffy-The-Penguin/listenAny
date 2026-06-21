<script lang="ts">
  import type { Song } from "./types";

  let { song, onPlay, onAddToPlaylist }: {
    song: Song;
    onPlay: () => void;
    onAddToPlaylist?: () => void;
  } = $props();

  function formatDuration(seconds: number): string {
    if (!seconds) return "0:00";
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${m}:${s.toString().padStart(2, "0")}`;
  }
</script>

<div class="song-card">
  <img
    src={song.thumbnail}
    alt={song.title}
    class="thumb"
    loading="lazy"
    onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='48' height='48' fill='%23333'%3E%3Crect width='48' height='48'/%3E%3C/svg%3E"; }}
  />
  <div class="info">
    <p class="title">{song.title}</p>
    <p class="artist">{song.artist}</p>
  </div>
  <span class="duration">{formatDuration(song.duration)}</span>
  <button class="play-btn" onclick={onPlay} title="Play">
    <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
      <path d="M8 5v14l11-7z"/>
    </svg>
  </button>
  {#if onAddToPlaylist}
    <button class="add-btn" onclick={onAddToPlaylist} title="Add to playlist">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M12 5v14M5 12h14"/>
      </svg>
    </button>
  {/if}
</div>

<style>
  .song-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    border-radius: 8px;
    transition: background 0.15s;
  }

  .song-card:hover {
    background: var(--bg-secondary);
  }

  .thumb {
    width: 44px;
    height: 44px;
    border-radius: 4px;
    object-fit: cover;
    flex-shrink: 0;
  }

  .info {
    flex: 1;
    min-width: 0;
  }

  .title {
    font-size: 14px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .artist {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .duration {
    font-size: 12px;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .play-btn, .add-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    padding: 6px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.15s;
    flex-shrink: 0;
  }

  .play-btn:hover, .add-btn:hover {
    color: var(--accent);
    background: rgba(225, 29, 72, 0.1);
  }
</style>
