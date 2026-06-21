<script lang="ts">
  import { favorites, queue, queueIndex, playRequest } from "./stores";
  import ArtistName from "./ArtistName.svelte";
  import type { Song } from "./types";

  let favs = $derived($favorites);

  function playAll(songs: Song[], index: number) {
    queue.set(songs);
    queueIndex.set(index);
    playRequest.set(songs[index]);
  }
</script>

<div class="favorites">
  <div class="header">
    <h2>Liked Songs</h2>
    <span class="count">{favs.length} song{favs.length !== 1 ? 's' : ''}</span>
  </div>

  {#if favs.length === 0}
    <div class="empty">
      <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
        <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/>
      </svg>
      <p>No liked songs yet</p>
      <p class="sub">Tap the heart icon on any song to add it here</p>
    </div>
  {:else}
    <div class="fav-list">
      {#each favs as song, i}
        <button class="fav-row" onclick={() => playAll(favs, i)}>
          <img src={song.thumbnail} alt="" class="fav-thumb" loading="lazy" />
          <div class="fav-info">
            <p class="fav-title">{song.title}</p>
            <p class="fav-artist"><ArtistName artist={song.artist} artistId={song.artist_id} /></p>
          </div>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="#e11d48" style="flex-shrink:0"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/></svg>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .favorites { height:100%; display:flex; flex-direction:column; padding-bottom:80px; }
  .header { padding:16px 16px 8px; display:flex; align-items:baseline; gap:10px; }
  .header h2 { font-size:22px; font-weight:700; }
  .count { font-size:13px; color:var(--text-secondary); }
  .empty { display:flex; flex-direction:column; align-items:center; gap:6px; padding:60px 20px; color:var(--text-secondary); text-align:center; }
  .empty p { font-size:14px; }
  .empty .sub { font-size:12px; color:var(--text-muted); }
  .fav-list { display:flex; flex-direction:column; gap:2px; padding:0 16px; }
  .fav-row { display:flex; align-items:center; gap:10px; width:100%; padding:8px 10px; border:none; background:none; color:inherit; cursor:pointer; border-radius:8px; text-align:left; transition:background .15s; }
  .fav-row:hover { background:var(--bg-secondary); }
  .fav-thumb { width:44px; height:44px; border-radius:4px; object-fit:cover; flex-shrink:0; background:var(--bg-tertiary); }
  .fav-info { flex:1; min-width:0; }
  .fav-title { font-size:13px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .fav-artist { font-size:11px; color:var(--text-secondary); }
</style>