<script lang="ts">
  import type { SearchResult } from "./types";
  import ArtistName from "./ArtistName.svelte";

  let { results, loading, onSelect }: {
    results: SearchResult[];
    loading: boolean;
    onSelect: (result: SearchResult) => void;
  } = $props();

  function formatDuration(seconds: number): string {
    if (!seconds) return "0:00";
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${m}:${s.toString().padStart(2, "0")}`;
  }
</script>

<div class="results">
  {#if loading}
    {#each Array(8) as _}
      <div class="skeleton">
        <div class="sk-thumb"></div>
        <div class="sk-info">
          <div class="sk-line w-3/4"></div>
          <div class="sk-line w-1/2"></div>
        </div>
      </div>
    {/each}
  {:else if results.length === 0}
    <div class="empty">
      <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
        <circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/>
      </svg>
      <p>Search for music</p>
      <span>Find songs, artists, and albums</span>
    </div>
  {:else}
    {#each results as result}
      <button class="card" onclick={() => onSelect(result)}>
        <img src={result.thumbnail} alt="" class="thumb" loading="lazy"
          onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='48' height='48' fill='%23222'%3E%3Crect width='48' height='48'/%3E%3C/svg%3E"; }}
        />
        <div class="info">
          <p class="title">{result.title}</p>
          <p class="artist"><ArtistName artist={result.artist} artistId={result.artist_id} /></p>
        </div>
        <span class="duration">{formatDuration(result.duration)}</span>
        <div class="play-indicator">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg>
        </div>
      </button>
    {/each}
  {/if}
</div>

<style>
  .results {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 12px;
    padding-bottom: 90px;
  }

  .card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
    border-radius: 10px;
    background: transparent;
    border: none;
    color: inherit;
    cursor: pointer;
    width: 100%;
    text-align: left;
    transition: background 0.2s;
    position: relative;
  }

  .card:hover { background: var(--bg-secondary); }
  .card:active { background: var(--bg-tertiary); }

  .thumb {
    width: 48px;
    height: 48px;
    border-radius: 6px;
    object-fit: cover;
    flex-shrink: 0;
    box-shadow: 0 2px 8px rgba(0,0,0,0.3);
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
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .artist-link {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    padding: 0;
    font-size: inherit;
    transition: color .15s;
  }

  .artist-link:hover {
    color: var(--accent);
    text-decoration: underline;
  }

  .duration {
    font-size: 12px;
    color: var(--text-secondary);
    flex-shrink: 0;
    font-variant-numeric: tabular-nums;
  }

  .play-indicator {
    opacity: 0;
    color: var(--accent);
    transition: opacity 0.2s;
    flex-shrink: 0;
    margin-left: 4px;
  }

  .card:hover .play-indicator { opacity: 1; }
  .card:hover .duration { opacity: 0; }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 100px 16px;
    color: var(--text-secondary);
  }
  .empty p { font-size: 16px; font-weight: 500; }
  .empty span { font-size: 13px; }

  .skeleton {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
  }

  .sk-thumb {
    width: 48px; height: 48px;
    border-radius: 6px;
    background: var(--bg-tertiary);
    animation: pulse 1.5s infinite;
  }

  .sk-info { flex: 1; display: flex; flex-direction: column; gap: 6px; }
  .sk-line {
    height: 12px;
    border-radius: 4px;
    background: var(--bg-tertiary);
    animation: pulse 1.5s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 0.4; }
    50% { opacity: 0.8; }
  }
</style>
