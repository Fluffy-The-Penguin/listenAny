<script lang="ts">
  import type { Playlist } from "./types";
  import ArtistName from "./ArtistName.svelte";

  let { playlist, onPlay, onRemove, onBack }: {
    playlist: Playlist;
    onPlay: (index: number) => void;
    onRemove: (videoId: string) => void;
    onBack: () => void;
  } = $props();

  function formatDuration(seconds: number): string {
    if (!seconds) return "0:00";
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${m}:${s.toString().padStart(2, "0")}`;
  }
</script>

<div class="playlist-view">
  <div class="playlist-header">
    <button class="back-btn" aria-label="Go back" onclick={onBack}>
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="m15 18-6-6 6-6"/>
      </svg>
    </button>
    <div>
      <h2>{playlist.name}</h2>
      <p class="song-count">{playlist.songs.length} songs</p>
    </div>
  </div>

  {#if playlist.songs.length === 0}
    <div class="empty">
      <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
        <path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>
      </svg>
      <p>No songs in this playlist</p>
      <span>Search and add songs from the search tab</span>
    </div>
  {:else}
    <div class="song-list">
      {#each playlist.songs as song, i}
        <div class="song-row" onclick={() => onPlay(i)} onkeydown={(e) => e.key === 'Enter' && onPlay(i)} role="button" tabindex="0">
          <span class="num">{i + 1}</span>
          <img src={song.thumbnail} alt="" class="thumb" loading="lazy"
            onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' height='40' fill='%23222'%3E%3Crect width='40' height='40'/%3E%3C/svg%3E"; }}
          />
          <div class="info">
            <p class="title">{song.title}</p>
            <p class="artist"><ArtistName artist={song.artist} artistId={song.artist_id} /></p>
          </div>
          <span class="duration">{formatDuration(song.duration)}</span>
          <button class="remove-btn" aria-label="Remove from playlist" onclick={(e) => { e.stopPropagation(); onRemove(song.id); }}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6 6 18M6 6l12 12"/>
            </svg>
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .playlist-view { height: 100%; display: flex; flex-direction: column; }

  .playlist-header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px;
    border-bottom: 1px solid var(--border);
  }

  .back-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    padding: 6px;
    border-radius: 8px;
    transition: all 0.15s;
  }
  .back-btn:hover { background: var(--bg-tertiary); color: var(--text-primary); }

  .playlist-header h2 { font-size: 20px; font-weight: 700; }
  .song-count { font-size: 13px; color: var(--text-secondary); margin-top: 2px; }

  .song-list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 8px;
  }

  .song-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 8px;
    border-radius: 8px;
    width: 100%;
    border: none;
    background: none;
    color: inherit;
    cursor: pointer;
    text-align: left;
    transition: background 0.15s;
  }
  .song-row:hover { background: var(--bg-secondary); }

  .num {
    width: 24px;
    text-align: center;
    font-size: 12px;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .thumb {
    width: 40px;
    height: 40px;
    border-radius: 4px;
    object-fit: cover;
    flex-shrink: 0;
  }

  .info { flex: 1; min-width: 0; }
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
  }
  .artist-link-sm { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:0; font-size:inherit; transition:color .15s; }
  .artist-link-sm:hover { color:var(--accent); text-decoration:underline; }

  .duration {
    font-size: 12px;
    color: var(--text-secondary);
    flex-shrink: 0;
    font-variant-numeric: tabular-nums;
  }

  .remove-btn {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    padding: 4px;
    border-radius: 4px;
    flex-shrink: 0;
    opacity: 0;
    transition: all 0.15s;
  }
  .song-row:hover .remove-btn { opacity: 1; }
  .remove-btn:hover { color: var(--accent); }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 80px 16px;
    color: var(--text-secondary);
  }
  .empty p { font-size: 16px; font-weight: 500; }
  .empty span { font-size: 13px; }
</style>
