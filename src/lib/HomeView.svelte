<script lang="ts">
  import { onMount } from "svelte";
  import { queue, queueIndex, playRequest, playlists } from "./stores";
  import { browseHome } from "./api";
  import ArtistName from "./ArtistName.svelte";
  import type { BrowseSection, Song } from "./types";

  let { onBrowse }: { onBrowse?: (browseId: string) => void } = $props();

  let sections = $state<BrowseSection[]>([]);
  let loading = $state(true);
  let error = $state("");

  function isPlaylistOrAlbum(id: string): boolean {
    return id.startsWith("OLAK") || id.startsWith("MPRE") || id.startsWith("VL") || id.startsWith("RDCL") || id.startsWith("RDAM") || id.startsWith("UC");
  }

  onMount(async () => {
    try {
      sections = await browseHome();
    } catch (e) {
      error = "Could not load recommendations";
      console.error("Browse failed:", e);
    }
    loading = false;
  });

  function handleItemClick(item: { id: string; title: string; artist: string; artist_id?: string; duration: number; thumbnail: string; url: string }) {
    if (isPlaylistOrAlbum(item.id)) {
      if (onBrowse) onBrowse(item.id);
      return;
    }
    const song: Song = {
      id: item.id, title: item.title, artist: item.artist, artist_id: (item as any).artist_id ?? undefined,
      duration: item.duration, thumbnail: item.thumbnail, url: item.url, local_path: null,
    };
    queue.update(q => {
      const idx = q.findIndex(s => s.id === song.id);
      if (idx >= 0) queueIndex.set(idx);
      else { queueIndex.set(q.length); return [...q, song]; }
      return q;
    });
    playRequest.set(song);
  }

  function fmt(s: number) { if (!s) return ""; const m = Math.floor(s / 60); const sec = s % 60; return `${m}:${sec.toString().padStart(2,"0")}`; }
</script>

<div class="home">
  <header class="home-header">
    <h1 class="greeting">Good evening</h1>
    <p class="subtitle">{$playlists.length > 0 ? `${$playlists.length} playlist${$playlists.length !== 1 ? 's' : ''}` : 'Start exploring music'}</p>
  </header>

  <div class="sections">
    {#if loading}
      {#each Array(3) as _}
        <div class="section-shimmer">
          <div class="shimmer-title"></div>
          <div class="shimmer-row">{#each Array(6) as _}<div class="shimmer-card"></div>{/each}</div>
        </div>
      {/each}
    {:else if error}
      <div class="empty-state">
        <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="12" cy="12" r="10"/><path d="M12 8v4M12 16h.01"/></svg>
        <p>{error}</p>
        <span>Try searching for music instead</span>
      </div>
    {:else}
      {#each sections as section}
        {#if section?.items?.length}
          <section class="section">
            <h2 class="section-title">{section.title}</h2>
            <div class="carousel">
              {#each section.items as item}
                <button class="card" onclick={() => handleItemClick(item)}>
                  <div class="card-img-wrap">
                    <img src={item.thumbnail} alt="" class="card-img" loading="lazy"
                      onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160' fill='%23222'%3E%3Crect width='160' height='160'/%3E%3C/svg%3E"; }}
                    />
                    <div class="card-play"><svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg></div>
                    {#if item.duration > 0}<span class="card-dur">{fmt(item.duration)}</span>{/if}
                  </div>
                  <p class="card-title">{item.title}</p>
                  <p class="card-artist"><ArtistName artist={item.artist} artistId={item.artist_id} /></p>
                </button>
              {/each}
            </div>
          </section>
        {/if}
      {/each}
      {#if sections.length === 0}
        <div class="empty-state">
          <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>
          <p>No recommendations available</p>
          <span>Search for any song to get started</span>
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .home { height:100%; display:flex; flex-direction:column; padding-bottom:80px; }
  .home-header { padding:16px 16px 8px; }
  .greeting { font-size:24px; font-weight:800; }
  .subtitle { font-size:13px; color:var(--text-secondary); margin-top:2px; }

  .sections { flex:1; overflow-y:auto; }
  .section { margin-bottom:16px; }
  .section-title { font-size:17px; font-weight:700; padding:0 0 0 20px; margin-bottom:8px; }

  .carousel { display:flex; gap:10px; padding:0 20px 4px 20px; overflow-x:auto; overflow-y:hidden; scroll-snap-type:x mandatory; -webkit-overflow-scrolling:touch; }
  .carousel::-webkit-scrollbar { height:0; }

  .card { flex:0 0 150px; scroll-snap-align:start; background:none; border:none; color:inherit; cursor:pointer; text-align:left; transition:transform .15s; }
  .card:hover { box-shadow:0 4px 20px rgba(0,0,0,0.3); border-radius:8px; }
  .card:hover .card-play { opacity:1; }
  .card-img-wrap { position:relative; width:150px; height:150px; border-radius:8px; overflow:hidden; margin-bottom:6px; background:var(--bg-tertiary); }
  .card-img { width:100%; height:100%; object-fit:cover; display:block; }
  .card-play { position:absolute; right:8px; bottom:8px; width:36px; height:36px; border-radius:50%; background:var(--accent); color:white; display:flex; align-items:center; justify-content:center; opacity:0; transform:translateY(0) scale(0.8); transition:all .2s; box-shadow:0 2px 8px rgba(0,0,0,0.4); }
  .card-dur { position:absolute; bottom:4px; left:4px; background:rgba(0,0,0,0.7); color:white; font-size:11px; padding:1px 5px; border-radius:3px; font-variant-numeric:tabular-nums; }
  .card-title { font-size:13px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; width:150px; }
  .card-artist { font-size:11px; color:var(--text-secondary); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; width:150px; }
  .artist-btn { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:0; font-size:inherit; transition:color .15s; }
  .artist-btn:hover { color:var(--accent); text-decoration:underline; }

  .empty-state { display:flex; flex-direction:column; align-items:center; justify-content:center; gap:8px; padding:80px 16px; color:var(--text-secondary); }
  .empty-state p { font-size:15px; font-weight:500; }
  .empty-state span { font-size:13px; }

  .section-shimmer { margin-bottom:16px; }
  .shimmer-title { height:18px; width:120px; background:var(--bg-tertiary); border-radius:4px; margin:0 16px 8px; animation:pulse 1.5s infinite; }
  .shimmer-row { display:flex; gap:10px; padding:0 16px; }
  .shimmer-card { flex:0 0 150px; height:190px; background:var(--bg-tertiary); border-radius:8px; animation:pulse 1.5s infinite; }
  @keyframes pulse { 0%,100% { opacity:0.4; } 50% { opacity:0.7; } }
</style>
