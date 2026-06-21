<script lang="ts">
  import ArtistName from "./ArtistName.svelte";
  import { queue, queueIndex, playRequest, currentView, currentBrowseId, favorites, playlists, pushNav, popNav } from "./stores";
  import { artistPage, albumPage, playlistPage } from "./api";
  import type { ArtistPage, AlbumPage, PlaylistPage as PlaylistPageT, SongItem, YTItem } from "./types";

  let { browseId }: { browseId: string } = $props();

  let artistData = $state<ArtistPage | null>(null);
  let albumData = $state<AlbumPage | null>(null);
  let playlistData = $state<PlaylistPageT | null>(null);
  let pageType = $state<"artist" | "album" | "playlist" | null>(null);
  let loading = $state(true);
  let error = $state("");

  let browseEl: HTMLDivElement;

  $effect(() => {
    const id = browseId;
    if (!id) return;
    loading = true; error = ""; artistData = null; albumData = null; playlistData = null;
    if (browseEl) browseEl.scrollTop = 0;

    if (id.startsWith("UC") || id.startsWith("UUMO")) {
      pageType = "artist";
      artistPage(id).then(d => { artistData = d; loading = false; }).catch(e => { error = String(e); loading = false; });
    } else if (id.startsWith("OLAK") || id.startsWith("MPRE")) {
      pageType = "album";
      albumPage(id).then(d => { albumData = d; loading = false; }).catch(e => { error = String(e); loading = false; });
    } else {
      pageType = "playlist";
      const cleanId = id.replace(/^VL/, "");
      playlistPage(cleanId).then(d => { playlistData = d; loading = false; }).catch(e => { error = String(e); loading = false; });
    }
  });

  function playSong(s: SongItem) {
    const song = { id: s.id, title: s.title, artist: s.artists.map(a => a.name).join(", "), artist_id: s.artists[0]?.id ?? null, duration: s.duration, thumbnail: s.thumbnail, url: `https://youtube.com/watch?v=${s.id}`, local_path: null };
    queue.update(q => { const idx = q.findIndex(i => i.id === song.id); if (idx >= 0) queueIndex.set(idx); else { queueIndex.set(q.length); return [...q, song]; } return q; });
    playRequest.set(song);
  }

  function playAllSongs(songs: SongItem[], start = 0) {
    queue.set(songs.map(s => ({ id: s.id, title: s.title, artist: s.artists.map(a => a.name).join(", "), artist_id: s.artists[0]?.id ?? null, duration: s.duration, thumbnail: s.thumbnail, url: `https://youtube.com/watch?v=${s.id}`, local_path: null })));
    queueIndex.set(start);
    playRequest.set({ id: songs[start].id, title: songs[start].title, artist: songs[start].artists.map(a => a.name).join(", "), artist_id: songs[start].artists[0]?.id ?? null, duration: songs[start].duration, thumbnail: songs[start].thumbnail, url: `https://youtube.com/watch?v=${songs[start].id}`, local_path: null });
  }

  function goToBrowse(id: string) { pushNav("browse", id); }

  function handleSectionItemClick(item: YTItem) {
    if (item.type === "Song") { playSong(item); }
    else { goToBrowse(item.type === "Album" ? item.browse_id : item.id); }
  }

  function fmt(s: number) { if (!s) return ""; const m = Math.floor(s / 60); const sec = s % 60; return `${m}:${sec.toString().padStart(2, "0")}`; }

  function getThumb(item: YTItem): string {
    if (item.type === "Song") return item.thumbnail;
    if (item.type === "Album") return item.thumbnail;
    return (item as any).thumbnail || "";
  }
</script>

<div class="browse" bind:this={browseEl}>
  {#if loading}
    <div class="shimmer-wrap"><div class="shimmer-hero"></div><div class="shimmer-list">{#each Array(12) as _}<div class="shimmer-line"></div>{/each}</div></div>
  {:else if error}
    <div class="empty"><p>{error}</p></div>
  {:else if pageType === "artist" && artistData}
    <div class="artist-page">
      <div class="artist-hero">
        <button class="top-back" onclick={popNav} aria-label="Back">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m15 18-6-6 6-6"/></svg>
        </button>
        <img src={artistData.artist.thumbnail || ""} alt="" class="hero-img" onerror={(e) => { (e.target as HTMLImageElement).style.display = "none"; }} />
        <div class="hero-overlay"></div>
        <div class="hero-info">
          <span class="hero-badge">ARTIST</span>
          <h1 class="hero-name">{artistData.artist.title}</h1>
          {#if artistData.subscriber_count}<p class="hero-sub">{artistData.subscriber_count}</p>{/if}
        </div>
      </div>
      <div class="body">
        {#each artistData.sections as section}
          {#if section.items.length > 0}
            <section class="section">
              <div class="section-header">
                <h2 class="section-title">{section.title}</h2>
                {#if section.more_endpoint}
                  <button class="more-btn" onclick={() => goToBrowse(section.more_endpoint!)}>See all →</button>
                {/if}
              </div>
              {#if section.items[0]?.type === "Song" || section.items[0]?.type === "Song"}
                <div class="track-list">
                  {#each section.items.slice(0, 5) as item, i}
                    <button class="track" onclick={() => handleSectionItemClick(item)}>
                      <span class="track-num">{i + 1}</span>
                      <img src={getThumb(item)} alt="" class="track-thumb" loading="lazy" onerror={(e) => { (e.target as HTMLImageElement).style.display = "none"; }} />
                      <div class="track-info">
                        <p class="track-title">{item.title}</p>
                        {#if item.type === "Song"}
                          <p class="track-artist"><ArtistName artist={item.artists.map(a => a.name).join(", ")} artistId={item.artists[0]?.id} /></p>
                        {/if}
                      </div>
                      {#if item.type === "Song"}<span class="track-dur">{fmt(item.duration)}</span>{/if}
                    </button>
                  {/each}
                </div>
              {:else}
                <div class="carousel">
                  {#each section.items as item}
                    <button class="card" onclick={() => handleSectionItemClick(item)}>
                      <div class="card-img-wrap">
                        <img src={getThumb(item)} alt="" class="card-img" loading="lazy" onerror={(e) => { (e.target as HTMLImageElement).style.display = "none"; }} />
                        <div class="card-play-i"><svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg></div>
                      </div>
                      <p class="card-title">{item.title}</p>
                      {#if item.type === "Album"}<p class="card-sub">{item.artists.map(a => a.name).join(", ")}</p>{/if}
                      {#if item.type === "Artist"}<p class="card-sub">{item.subscriber_count || "Artist"}</p>{/if}
                      {#if item.type === "Playlist"}<p class="card-sub">{item.author?.name || ""}</p>{/if}
                    </button>
                  {/each}
                </div>
              {/if}
            </section>
          {/if}
        {/each}
      </div>
    </div>

  {:else if pageType === "album" && albumData}
    <div class="sub-page">
      <div class="sub-hero" style="background:linear-gradient(180deg, rgba(99,102,241,0.15), var(--bg-primary))">
        <button class="top-back" onclick={popNav} aria-label="Back">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m15 18-6-6 6-6"/></svg>
        </button>
        <div class="sub-hero-inner">
          <img src={albumData.album.thumbnail} alt="" class="sub-img" onerror={(e) => { (e.target as HTMLImageElement).style.display = "none"; }} />
          <div class="sub-info">
            <span class="hero-badge">ALBUM</span>
            <h1 class="hero-name">{albumData.album.title}</h1>
            <p class="sub-meta">
              {#each albumData.album.artists as a, i}
                {#if i > 0}, {/if}
                {#if a.id}<button class="artist-link" onclick={() => goToBrowse(a.id)}>{a.name}</button>{:else}{a.name}{/if}
              {/each}
              {#if albumData.album.year} · {albumData.album.year}{/if}
            </p>
            <p class="sub-count">{albumData.songs.length} songs</p>
            <button class="play-all-btn" onclick={() => playAllSongs(albumData.songs)}>
              <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg>
              Play All
            </button>
          </div>
        </div>
      </div>
      <div class="track-list">
        {#each albumData.songs as song, i}
          <button class="track" onclick={() => playAllSongs(albumData.songs, i)}>
            <span class="track-num">{i + 1}</span>
            <div class="track-info"><p class="track-title">{song.title}</p></div>
            <span class="track-dur">{fmt(song.duration)}</span>
          </button>
        {/each}
      </div>
    </div>

  {:else if pageType === "playlist" && playlistData}
    <div class="sub-page">
      <div class="sub-hero" style="background:linear-gradient(180deg, rgba(34,197,94,0.15), var(--bg-primary))">
        <button class="top-back" onclick={popNav} aria-label="Back">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m15 18-6-6 6-6"/></svg>
        </button>
        <div class="sub-hero-inner">
          <img src={playlistData.playlist.thumbnail || ""} alt="" class="sub-img" onerror={(e) => { (e.target as HTMLImageElement).style.display = "none"; }} />
          <div class="sub-info">
            <span class="hero-badge">PLAYLIST</span>
            <h1 class="hero-name">{playlistData.playlist.title}</h1>
            <p class="sub-meta">{playlistData.playlist.author?.name || ""} · {playlistData.songs.length} songs</p>
            <button class="play-all-btn" onclick={() => playAllSongs(playlistData.songs)}>
              <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg>
              Play All
            </button>
          </div>
        </div>
      </div>
      <div class="track-list">
        {#each playlistData.songs as song, i}
          <button class="track" onclick={() => playAllSongs(playlistData.songs, i)}>
            <span class="track-num">{i + 1}</span>
            <img src={song.thumbnail} alt="" class="track-thumb" loading="lazy" />
            <div class="track-info">
              <p class="track-title">{song.title}</p>
              {#if song.artists.length > 0}
                <p class="track-artist"><ArtistName artist={song.artists.map(a => a.name).join(", ")} artistId={song.artists[0]?.id} /></p>
              {/if}
            </div>
            <span class="track-dur">{fmt(song.duration)}</span>
          </button>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .browse { height:100%; overflow-y:auto; padding-bottom:80px; }
  .top-back { position:absolute; top:16px; left:16px; z-index:10; background:rgba(0,0,0,0.4); border:none; color:white; width:36px; height:36px; border-radius:50%; cursor:pointer; display:flex; align-items:center; justify-content:center; backdrop-filter:blur(4px); }
  .top-back:hover { background:rgba(0,0,0,0.6); }
  .artist-hero { position:relative; height:320px; overflow:hidden; display:flex; align-items:flex-end; }
  .hero-img { position:absolute; inset:0; width:100%; height:100%; object-fit:cover; }
  .hero-overlay { position:absolute; inset:0; background:linear-gradient(0deg, var(--bg-primary) 0%, transparent 55%, rgba(0,0,0,0.3) 100%); }
  .hero-info { position:relative; z-index:1; padding:24px; width:100%; }
  .hero-badge { font-size:11px; font-weight:700; letter-spacing:1.5px; color:rgba(255,255,255,0.7); }
  .hero-name { font-size:32px; font-weight:800; margin:4px 0; color:white; text-shadow:0 2px 10px rgba(0,0,0,0.3); }
  .hero-sub { font-size:14px; color:rgba(255,255,255,0.7); }
  .body { margin-top:-8px; position:relative; z-index:2; }
  .section { margin-bottom:20px; }
  .section-header { display:flex; align-items:center; justify-content:space-between; padding:0 16px; margin-bottom:8px; }
  .section-title { font-size:17px; font-weight:700; padding-left:20px; }
  .more-btn { background:none; border:none; color:var(--text-secondary); font-size:13px; cursor:pointer; padding:4px 8px; border-radius:6px; }
  .more-btn:hover { color:var(--text-primary); }
  .play-all-btn { display:inline-flex; align-items:center; gap:6px; background:var(--accent); color:white; border:none; padding:8px 16px; border-radius:20px; font-size:13px; font-weight:600; cursor:pointer; transition:all .15s; }
  .play-all-btn:hover { background:var(--accent-hover); transform:scale(1.02); }
  .track-list { padding:0 8px; }
  .track { display:flex; align-items:center; gap:10px; padding:8px; width:100%; border:none; background:none; color:inherit; cursor:pointer; border-radius:8px; text-align:left; transition:background .15s; }
  .track:hover { background:var(--bg-secondary); }
  .track-num { width:24px; text-align:center; font-size:12px; color:var(--text-secondary); flex-shrink:0; }
  .track-thumb { width:40px; height:40px; border-radius:4px; object-fit:cover; flex-shrink:0; }
  .track-info { flex:1; min-width:0; }
  .track-title { font-size:14px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .track-artist { font-size:12px; color:var(--text-secondary); }
  .track-dur { font-size:12px; color:var(--text-secondary); flex-shrink:0; font-variant-numeric:tabular-nums; }
  .carousel { display:flex; gap:10px; padding:0 20px 4px; overflow-x:auto; scroll-snap-type:x mandatory; -webkit-overflow-scrolling:touch; }
  .carousel::-webkit-scrollbar { height:0; }
  .card { flex:0 0 155px; background:none; border:none; color:inherit; cursor:pointer; text-align:left; transition:all .15s; }
  .card:hover { box-shadow:0 4px 20px rgba(0,0,0,0.3); border-radius:8px; }
  .card:hover .card-play-i { opacity:1; }
  .card-img-wrap { position:relative; width:155px; height:155px; border-radius:8px; overflow:hidden; margin-bottom:8px; background:var(--bg-tertiary); }
  .card-img { width:100%; height:100%; object-fit:cover; }
  .card-play-i { position:absolute; right:8px; bottom:8px; width:36px; height:36px; border-radius:50%; background:var(--accent); color:white; display:flex; align-items:center; justify-content:center; opacity:0; transition:opacity .2s; box-shadow:0 2px 8px rgba(0,0,0,0.4); }
  .card-title { font-size:13px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; width:155px; }
  .card-sub { font-size:11px; color:var(--text-secondary); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; width:155px; }
  .sub-page { padding-bottom:80px; }
  .sub-hero { position:relative; padding:60px 24px 24px; }
  .sub-hero-inner { display:flex; gap:20px; align-items:flex-end; }
  .sub-img { width:180px; height:180px; border-radius:8px; object-fit:cover; box-shadow:0 8px 30px rgba(0,0,0,0.4); flex-shrink:0; background:var(--bg-tertiary); }
  .sub-info { flex:1; }
  .sub-meta { font-size:14px; color:var(--text-secondary); margin:4px 0 8px; display:flex; align-items:center; gap:4px; flex-wrap:wrap; }
  .sub-count { font-size:13px; color:var(--text-secondary); margin-bottom:10px; }
  .artist-link { background:none; border:none; color:var(--text-primary); cursor:pointer; padding:0; font-size:inherit; font-weight:500; transition:color .15s; }
  .artist-link:hover { color:var(--accent); text-decoration:underline; }
  .empty { display:flex; align-items:center; justify-content:center; padding:60px; color:var(--text-secondary); }
  .shimmer-wrap { padding:0; }
  .shimmer-hero { height:320px; background:var(--bg-tertiary); animation:pulse 1.5s infinite; }
  .shimmer-list { padding:16px; display:flex; flex-direction:column; gap:8px; }
  .shimmer-line { height:52px; background:var(--bg-tertiary); border-radius:8px; animation:pulse 1.5s infinite; }
  @keyframes pulse { 0%,100% { opacity:0.4; } 50% { opacity:0.7; } }
</style>
