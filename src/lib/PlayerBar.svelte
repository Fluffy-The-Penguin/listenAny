<script lang="ts">
  import { get } from "svelte/store";
  import ArtistName from "./ArtistName.svelte";
  import { playerState, queue, queueIndex, showNowPlaying, playRequest, favorites, currentSong, shuffle, repeat, playlists, currentView, currentBrowseId } from "./stores";
  import { getAudioStream, addFavorite, removeFavorite, addToPlaylist } from "./api";
  import type { Song } from "./types";

  let audioEl: HTMLAudioElement;
  let showQueue = $state(false);
  let showMenu = $state(false);
  let isDragging = $state(false);
  let volume = $state(1);

  let state = $derived($playerState);
  let current = $derived($queueIndex >= 0 && $queueIndex < $queue.length ? $queue[$queueIndex] : undefined);
  let progress = $state(0);
  let buffered = $state(0);

  let favSet = $derived(new Set($favorites.map(f => f.id)));
  let isFav = $derived(current ? favSet.has(current.id) : false);

  function fmt(s: number) { if (!s || !isFinite(s)) return "0:00"; const m = Math.floor(s / 60); const sec = Math.floor(s % 60); return `${m}:${sec.toString().padStart(2, "0")}`; }

  async function playSong(song: Song) {
    playerState.update(s => ({ ...s, song, loading: true }));
    try {
      const stream = await getAudioStream(song.id);
      playerState.update(s => ({ ...s, stream, loading: false, isPlaying: true, currentTime: 0, duration: stream.duration }));
      audioEl.src = stream.url;
      await audioEl.play();
    } catch (e) { console.error(e); playerState.update(s => ({ ...s, loading: false, isPlaying: false })); }
  }

  $effect(() => { const req = $playRequest; if (req) { playSong(req); playRequest.set(null); } });
  $effect(() => { const song = $currentSong; if (song) { const cur = $playerState.song; if (!cur || cur.id !== song.id && $queueIndex >= 0) playSong(song); } });

  function handleTimeUpdate() { if (audioEl && !isDragging) progress = audioEl.currentTime; }
  function handleLoadedMetadata() { if (audioEl) playerState.update(s => ({ ...s, duration: audioEl.duration })); }

  function handleEnded() {
    const rep = get(repeat);
    if (rep === "one") { audioEl.currentTime = 0; audioEl.play(); return; }
    if (get(shuffle)) { queueIndex.set(Math.floor(Math.random() * $queue.length)); return; }
    if ($queueIndex < $queue.length - 1) queueIndex.set($queueIndex + 1);
    else if (rep === "all") queueIndex.set(0);
    else playerState.update(s => ({ ...s, isPlaying: false }));
  }

  function togglePlay() {
    if (!current) return;
    if (state.loading) return;
    if (state.isPlaying) { audioEl.pause(); playerState.update(s => ({ ...s, isPlaying: false })); }
    else { audioEl.play().then(() => playerState.update(s => ({ ...s, isPlaying: true }))); }
  }

  function seek(e: MouseEvent) {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const pct = (e.clientX - rect.left) / rect.width;
    audioEl.currentTime = pct * state.duration;
    progress = pct * state.duration;
  }

  function next() {
    if (get(shuffle)) queueIndex.set(Math.floor(Math.random() * $queue.length));
    else if ($queueIndex < $queue.length - 1) queueIndex.set($queueIndex + 1);
    else if (get(repeat) === "all") queueIndex.set(0);
  }

  function prev() {
    if ($queueIndex > 0) queueIndex.set($queueIndex - 1);
  }

  async function toggleFav() {
    if (!current) return;
    if (isFav) { await removeFavorite(current.id); favorites.update(f => f.filter(s => s.id !== current.id)); }
    else { await addFavorite(current); favorites.update(f => [current, ...f]); }
  }

  async function handleAddToPlaylist(pl: { id: number; name: string; songs: Song[] }) {
    if (!current) return;
    if (pl.songs.some(s => s.id === current.id)) { showMenu = false; return; }
    await addToPlaylist(pl.id, current);
    playlists.update(all => all.map(p => p.id === pl.id ? { ...p, songs: [...p.songs, current] } : p));
    showMenu = false;
  }
</script>

<audio bind:this={audioEl} ontimeupdate={handleTimeUpdate} onloadedmetadata={handleLoadedMetadata} onended={handleEnded}
  onprogress={() => { if (audioEl?.buffered.length) buffered = audioEl.buffered.end(audioEl.buffered.length - 1); }}
></audio>

<div class="player-bar" class:has-track={!!current}>
  <div class="progress-strip" onclick={seek} role="slider" tabindex="0">
    <div class="strip-bg"></div>
    <div class="strip-buffered" style="width:{(state.duration>0?buffered/state.duration*100:0)}%"></div>
    <div class="strip-fill" style="width:{(state.duration>0?progress/state.duration*100:0)}%"></div>
  </div>

  <div class="main-row">
    <button class="track-info" onclick={() => current && showNowPlaying.set(true)}>
      {#if current}
        <img src={current.thumbnail} alt="" class="thumb" />
        <div class="text">
          <p class="title">{current.title}</p>
          <p class="artist">{current.artist}</p>
        </div>
      {:else}
        <div class="text" style="padding:8px 0"><p class="title" style="color:var(--text-muted)">No track</p></div>
      {/if}
    </button>

    <button class="fav-btn" class:active={isFav} onclick={toggleFav} disabled={!current} aria-label="Favorite">
      <svg width="16" height="16" viewBox="0 0 24 24" fill={isFav ? "currentColor" : "none"} stroke="currentColor" stroke-width="2">
        <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/>
      </svg>
    </button>

    <div class="center-controls">
      <button class="ctrl-btn" onclick={prev} disabled={!current} aria-label="Previous">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M6 6h2v12H6zm3.5 6 8.5 6V6z"/></svg>
      </button>
      <button class="play-btn" class:loading={state.loading} onclick={togglePlay} disabled={!current||state.loading} aria-label={state.isPlaying?"Pause":"Play"}>
        {#if state.loading}
          <svg class="spinner" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
            <circle cx="12" cy="12" r="10" stroke-dasharray="31.4 31.4" stroke-linecap="round"/>
          </svg>
        {:else if state.isPlaying}
          <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><path d="M6 4h4v16H6zM14 4h4v16h-4z"/></svg>
        {:else}
          <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg>
        {/if}
      </button>
      <button class="ctrl-btn" onclick={next} disabled={!current} aria-label="Next">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z"/></svg>
      </button>
    </div>

    <div class="right-controls" onmouseleave={() => { const el = document.querySelector('.vol-expand'); if (el) (el as HTMLElement).style.width = '0'; }}>
      <button class="ctrl-btn sm" onclick={() => showQueue = !showQueue} aria-label="Queue">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M8 6h13"/><path d="M8 12h13"/><path d="M8 18h13"/><path d="M3 6h.01M3 12h.01M3 18h.01"/>
        </svg>
      </button>
      <div class="vol-wrap" onmouseenter={(e) => { const el = e.currentTarget.querySelector('.vol-expand'); if (el) (el as HTMLElement).style.width = '60px'; }} onmouseleave={(e) => { const el = e.currentTarget.querySelector('.vol-expand'); if (el) (el as HTMLElement).style.width = '0'; }}>
        <button class="ctrl-btn sm" aria-label="Volume">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
            <path d="M3 9v6h4l5 5V4L7 9H3zm13.5 3A4.5 4.5 0 0 0 14 8.5v7a4.49 4.49 0 0 0 2.5-3.5zm2.5 0A7.5 7.5 0 0 0 14 5.5v2a5.5 5.5 0 0 1 0 9v2a7.5 7.5 0 0 0 5-7.5z"/>
          </svg>
        </button>
        <div class="vol-expand" onclick={(e) => {
          const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
          const v = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
          const audio = document.querySelector("audio");
          if (audio) audio.volume = v;
          volume = v;
          playerState.update(s => ({...s, volume: v}));
        }}>
          <div class="vol-fill-bar" style="width:{volume*100}%"></div>
        </div>
      </div>
      {#if current}
        <button class="ctrl-btn sm" onclick={() => showMenu = !showMenu} aria-label="More">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="12" r="1"/><circle cx="12" cy="5" r="1"/><circle cx="12" cy="19" r="1"/>
          </svg>
        </button>
      {/if}
    </div>
  </div>
</div>

<!-- Queue panel -->
{#if showQueue}
  <div class="overlay" onclick={() => showQueue = false} role="presentation">
    <div class="panel queue-panel" onclick={(e) => e.stopPropagation()} role="dialog">
      <div class="panel-header">
        <h3>Queue <span class="count">{$queue.length}</span></h3>
        <button class="close-btn" onclick={() => showQueue = false} aria-label="Close"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M18 6 6 18M6 6l12 12"/></svg></button>
      </div>
      <div class="queue-list">
        {#each $queue as song, i}
          <button class="q-item" class:active={i === $queueIndex} onclick={() => queueIndex.set(i)}>
            <span class="q-num">{i+1}</span>
            <img src={song.thumbnail} alt="" class="q-thumb" />
            <div class="q-info">
              <p class="q-title">{song.title}</p>
              <p class="q-artist"><ArtistName artist={song.artist} artistId={song.artist_id} /></p>
            </div>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}

<!-- Add to playlist menu -->
{#if showMenu}
  <div class="overlay" onclick={() => showMenu = false} role="presentation">
    <div class="panel add-panel" onclick={(e) => e.stopPropagation()}>
      <div class="panel-header">
        <h3>Add to Playlist</h3>
        <button class="close-btn" onclick={() => showMenu = false} aria-label="Close"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M18 6 6 18M6 6l12 12"/></svg></button>
      </div>
      <div class="add-list">
        {#each $playlists as pl}
          <button class="add-item" onclick={() => handleAddToPlaylist(pl)}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 5v14M5 12h14"/></svg>
            {pl.name}
          </button>
        {:else}
          <p class="empty-add">No playlists yet — create one in Library</p>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .player-bar { flex-shrink:0; background:var(--bg-secondary); border-top:1px solid var(--border); z-index:100; display:flex; flex-direction:column; }
  .player-bar.has-track { background:rgba(18,18,20,0.97); backdrop-filter:blur(20px); }
  .progress-strip { position:relative; height:3px; cursor:pointer; width:100%; }
  .progress-strip:hover { height:5px; }
  .strip-bg { position:absolute; inset:0; background:var(--bg-elevated); }
  .strip-buffered { position:absolute; top:0; left:0; height:100%; background:#2a2a2e; transition:width .3s; }
  .strip-fill { position:absolute; top:0; left:0; height:100%; background:var(--accent); transition:width .1s linear; }
  .main-row { display:flex; align-items:center; gap:8px; padding:8px 12px; min-height:56px; }
  .track-info { display:flex; align-items:center; gap:10px; flex:1; min-width:0; background:none; border:none; color:inherit; cursor:pointer; text-align:left; padding:0; }
  .thumb { width:38px; height:38px; border-radius:6px; object-fit:cover; flex-shrink:0; box-shadow:0 2px 8px rgba(0,0,0,0.3); }
  .text { min-width:0; }
  .title { font-size:13px; font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .artist { font-size:11px; color:var(--text-secondary); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }

  .fav-btn { background:none; border:none; color:var(--text-muted); cursor:pointer; padding:6px; border-radius:50%; display:flex; align-items:center; justify-content:center; flex-shrink:0; transition:all .15s; }
  .fav-btn:disabled { opacity:0.3; cursor:default; }
  .fav-btn:not(:disabled):hover { color:var(--text-secondary); }
  .fav-btn.active { color:#e11d48; }

  .center-controls { display:flex; align-items:center; gap:2px; flex-shrink:0; }
  .ctrl-btn { background:none; border:none; color:var(--text-primary); cursor:pointer; padding:6px; border-radius:50%; display:flex; align-items:center; justify-content:center; transition:all .15s; }
  .ctrl-btn:disabled { opacity:0.25; cursor:default; }
  .ctrl-btn:not(:disabled):hover { color:var(--accent); }
  .ctrl-btn.sm { color:var(--text-secondary); }
  .ctrl-btn.sm:hover { color:var(--text-primary); }

  .play-btn { background:var(--accent); border:none; color:white; width:34px; height:34px; border-radius:50%; cursor:pointer; display:flex; align-items:center; justify-content:center; transition:all .15s; }
  .play-btn:disabled { opacity:0.4; }
  .play-btn:not(:disabled):hover { background:var(--accent-hover); transform:scale(1.05); }
  .play-btn:not(:disabled):active { transform:scale(0.95); }
  .play-btn.loading { animation:pulse-btn .8s ease-in-out infinite; }
  .spinner { animation:spin .8s linear infinite; }
  @keyframes spin { to { transform:rotate(360deg); } }
  @keyframes pulse-btn { 0%,100% { box-shadow:0 0 0 0 rgba(225,29,72,0.4); } 50% { box-shadow:0 0 0 8px rgba(225,29,72,0); } }

  .right-controls { display:flex; align-items:center; gap:0; flex-shrink:0; }

  .vol-wrap { display:flex; align-items:center; gap:4px; position:relative; }
  .vol-expand { width:0; height:4px; background:var(--bg-elevated); border-radius:2px; cursor:pointer; overflow:hidden; transition:width .2s ease; }
  .vol-expand:hover { height:4px; }
  .vol-fill-bar { height:100%; background:var(--text-secondary); border-radius:2px; transition:width .05s; }

  .overlay { position:fixed; inset:0; background:rgba(0,0,0,0.6); z-index:200; display:flex; justify-content:flex-end; backdrop-filter:blur(4px); }
  .panel { width:320px; max-width:90vw; background:var(--bg-secondary); height:100%; display:flex; flex-direction:column; border-left:1px solid var(--border); animation:slideIn .2s ease-out; }
  .add-panel { width:280px; }
  @keyframes slideIn { from { transform:translateX(100%); } to { transform:translateX(0); } }
  .panel-header { display:flex; align-items:center; justify-content:space-between; padding:16px; border-bottom:1px solid var(--border); }
  .panel-header h3 { font-size:16px; font-weight:600; }
  .count { font-size:12px; color:var(--text-secondary); font-weight:400; margin-left:6px; }
  .close-btn { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:4px; border-radius:4px; }
  .close-btn:hover { color:var(--text-primary); }
  .queue-list, .add-list { flex:1; overflow-y:auto; }
  .q-item { display:flex; align-items:center; gap:10px; padding:10px 16px; width:100%; border:none; background:none; color:var(--text-primary); cursor:pointer; text-align:left; transition:background .15s; }
  .q-item:hover { background:var(--bg-tertiary); }
  .q-item.active { background:rgba(225,29,72,0.12); border-left:3px solid var(--accent); }
  .q-num { font-size:12px; color:var(--text-secondary); width:20px; text-align:center; flex-shrink:0; }
  .q-thumb { width:36px; height:36px; border-radius:4px; object-fit:cover; flex-shrink:0; }
  .q-info { flex:1; min-width:0; }
  .q-title { font-size:13px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .q-artist { font-size:11px; color:var(--text-secondary); }
  .artist-btn-sm { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:0; font-size:inherit; transition:color .15s; }
  .artist-btn-sm:hover { color:var(--accent); text-decoration:underline; }
  .add-item { display:flex; align-items:center; gap:12px; padding:14px 16px; width:100%; border:none; background:none; color:var(--text-primary); cursor:pointer; text-align:left; font-size:14px; transition:background .15s; }
  .add-item:hover { background:var(--bg-tertiary); }
  .empty-add { padding:16px; color:var(--text-secondary); font-size:13px; }
</style>
