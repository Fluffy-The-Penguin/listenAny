<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { playerState, queue, queueIndex, showNowPlaying, shuffle, repeat, favorites } from "./stores";
  import { addFavorite, removeFavorite } from "./api";

  let state = $derived($playerState);
  let current = $derived($queue[$queueIndex]);
  let progress = $state(0);
  let volume = $state(1);
  let showVol = $state(false);
  let interval: ReturnType<typeof setInterval>;

  let favSet = $derived(new Set($favorites.map(f => f.id)));
  let isFav = $derived(current ? favSet.has(current.id) : false);

  function fmt(s: number) { if (!s || !isFinite(s)) return "0:00"; const m = Math.floor(s / 60); const sec = Math.floor(s % 60); return `${m}:${sec.toString().padStart(2,"0")}`; }

  function getAudio(): HTMLAudioElement | null { return document.querySelector("audio"); }

  onMount(() => {
    interval = setInterval(() => {
      const audio = getAudio();
      if (audio && !audio.paused) progress = audio.currentTime;
    }, 200);
  });

  onDestroy(() => clearInterval(interval));

  $effect(() => {
    const unsub = showNowPlaying.subscribe(v => {
      if (v) { const audio = getAudio(); if (audio) progress = audio.currentTime; }
    });
    return unsub;
  });

  function handleSeek(e: MouseEvent) {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const pct = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const audio = getAudio();
    if (audio) audio.currentTime = pct * state.duration;
    progress = pct * state.duration;
  }

  function togglePlay() {
    if (!current || state.loading) return;
    const audio = getAudio();
    if (!audio) return;
    if (state.isPlaying) { audio.pause(); playerState.update(s => ({...s, isPlaying: false})); }
    else { audio.play().then(() => playerState.update(s => ({...s, isPlaying: true}))); }
  }

  function next() {
    if ($shuffle) queueIndex.set(Math.floor(Math.random() * $queue.length));
    else if ($queueIndex < $queue.length - 1) queueIndex.set($queueIndex + 1);
    else if ($repeat === "all") queueIndex.set(0);
  }
  function prev() { if ($queueIndex > 0) queueIndex.set($queueIndex - 1); }
  function toggleShuffle() { shuffle.update(v => !v); }
  function cycleRepeat() {
    repeat.update(m => { const modes: ("none"|"all"|"one")[] = ["none","all","one"]; return modes[(modes.indexOf(m) + 1) % modes.length]; });
  }

  async function toggleFav() {
    if (!current) return;
    if (isFav) { await removeFavorite(current.id); favorites.update(f => f.filter(s => s.id !== current.id)); }
    else { await addFavorite(current); favorites.update(f => [current, ...f]); }
  }

  function setVol(e: MouseEvent) {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const v = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const audio = getAudio();
    if (audio) audio.volume = v;
    volume = v;
    playerState.update(s => ({...s, volume: v}));
  }
</script>

{#if current}
  <div class="np" class:visible={$showNowPlaying}>
    <div class="backdrop" style="background-image:url({current.thumbnail})"></div>
    <div class="content">
      <div class="top-bar">
        <button class="top-btn" onclick={() => showNowPlaying.set(false)} aria-label="Minimize">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m18 15-6-6-6 6"/></svg>
        </button>
        <span class="top-label">NOW PLAYING</span>
        <div style="width:36px"></div>
      </div>

      <div class="art-section">
        <div class="art-wrapper" class:playing={state.isPlaying} class:paused={!state.isPlaying}>
          <img src={current.thumbnail} alt="" class="art" />
          <div class="vinyl-hole"></div>
        </div>
      </div>

      <div class="track-info">
        <div class="track-text">
          <h2 class="track-title">{current.title}</h2>
          <p class="track-artist">{current.artist}</p>
        </div>
        <button class="fav-btn-lg" class:active={isFav} onclick={toggleFav} aria-label="Favorite">
          <svg width="24" height="24" viewBox="0 0 24 24" fill={isFav ? "currentColor" : "none"} stroke="currentColor" stroke-width="2">
            <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/>
          </svg>
        </button>
      </div>

      <div class="progress-section">
        <div class="progress-bar" onclick={handleSeek} role="slider" tabindex="0" aria-valuenow={progress} onkeydown={(e) => { if (e.key === 'ArrowRight') handleSeek as any; }}>
          <div class="progress-bg"></div>
          <div class="progress-filled" style="width:{(state.duration>0?progress/state.duration*100:0)}%"></div>
          <div class="progress-dot" style="left:{(state.duration>0?progress/state.duration*100:0)}%"></div>
        </div>
        <div class="time-labels"><span>{fmt(progress)}</span><span>{fmt(state.duration)}</span></div>
      </div>

      <div class="controls-row">
        <button class="mode-btn" class:active={$shuffle} onclick={toggleShuffle} aria-label="Shuffle">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M16 3h5v5"/><path d="M4 20L21 3"/><path d="M21 16v5h-5"/><path d="M15 15l6 6"/><path d="M4 4l5 5"/>
          </svg>
        </button>
        <button class="ctrl-btn" onclick={prev} aria-label="Previous">
          <svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor"><path d="M6 6h2v12H6zm3.5 6 8.5 6V6z"/></svg>
        </button>
        <button class="play-btn-lg" class:loading={state.loading} onclick={togglePlay} disabled={state.loading} aria-label={state.isPlaying?"Pause":"Play"}>
          {#if state.loading}
            <svg class="sp-lg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><circle cx="12" cy="12" r="10" stroke-dasharray="31.4 31.4" stroke-linecap="round"/></svg>
          {:else if state.isPlaying}
            <svg width="32" height="32" viewBox="0 0 24 24" fill="currentColor"><path d="M6 4h4v16H6zM14 4h4v16h-4z"/></svg>
          {:else}
            <svg width="32" height="32" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg>
          {/if}
        </button>
        <button class="ctrl-btn" onclick={next} aria-label="Next">
          <svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor"><path d="M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z"/></svg>
        </button>
        <button class="mode-btn" class:active={$repeat !== "none"} onclick={cycleRepeat} aria-label="Repeat">
          {#if $repeat === "one"}
            <div style="position:relative;display:inline-flex">
              <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 1l4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="M7 23l-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>
              <span class="repeat-one">1</span>
            </div>
          {:else}
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 1l4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="M7 23l-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>
          {/if}
        </button>
      </div>

      <div class="volume-row"
        onmouseenter={() => showVol = true}
        onmouseleave={() => showVol = false}
      >
        <button class="vol-icon" onclick={() => showVol = !showVol} aria-label="Volume">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" style="flex-shrink:0">
            {#if volume === 0}
              <path d="M3 9v6h4l5 5V4L7 9H3zm13 0l-3.5 3.5L16 16"/>
            {:else}
              <path d="M3 9v6h4l5 5V4L7 9H3zm13.5 3A4.5 4.5 0 0 0 14 8.5v7a4.49 4.49 0 0 0 2.5-3.5zm2.5 0A7.5 7.5 0 0 0 14 5.5v2a5.5 5.5 0 0 1 0 9v2a7.5 7.5 0 0 0 5-7.5z"/>
            {/if}
          </svg>
        </button>
        <div class="vol-slider" class:expanded={showVol}>
          <div class="vol-track" onclick={setVol} role="slider" tabindex="0" aria-valuenow={Math.round(volume*100)} onkeydown={(e) => { if (e.key === 'ArrowRight') setVol as any; }}>
            <div class="vol-fill" style="width:{volume*100}%"></div>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .np { position:fixed; inset:0; z-index:500; display:flex; flex-direction:column; opacity:0; pointer-events:none; transition:opacity .35s ease; }
  .np.visible { opacity:1; pointer-events:all; }
  .backdrop { position:absolute; inset:0; background-size:cover; background-position:center; filter:blur(70px) brightness(0.25); transform:scale(1.1); }
  .content { position:relative; z-index:1; flex:1; display:flex; flex-direction:column; padding:16px 24px; gap:4px; height:100%; }

  .top-bar { display:flex; align-items:center; justify-content:space-between; padding:4px 0; flex-shrink:0; }
  .top-label { font-size:11px; font-weight:700; color:var(--text-secondary); letter-spacing:1.5px; }
  .top-btn { background:rgba(255,255,255,0.08); border:none; color:var(--text-primary); width:36px; height:36px; border-radius:50%; cursor:pointer; display:flex; align-items:center; justify-content:center; transition:background .15s; }
  .top-btn:hover { background:rgba(255,255,255,0.15); }

  .art-section { flex:1; display:flex; align-items:center; justify-content:center; min-height:0; padding:8px 0; }
  .art-wrapper { position:relative; width:min(58vh,58vw,360px); aspect-ratio:1; border-radius:50%; overflow:hidden; box-shadow:0 20px 60px rgba(0,0,0,0.5); }
  .art-wrapper.playing { animation:spin-slow 8s linear infinite; }
  .art-wrapper.paused { animation-play-state:paused; }
  .art { width:100%; height:100%; object-fit:cover; display:block; }
  .vinyl-hole { position:absolute; top:50%; left:50%; width:14%; height:14%; transform:translate(-50%,-50%); border-radius:50%; background:var(--bg-primary); border:2px solid rgba(255,255,255,0.1); }

  .track-info { display:flex; align-items:center; gap:12px; flex-shrink:0; padding:4px 0; }
  .track-text { flex:1; min-width:0; }
  .track-title { font-size:20px; font-weight:700; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .track-artist { font-size:14px; color:var(--text-secondary); }
  .fav-btn-lg { background:none; border:none; color:var(--text-muted); cursor:pointer; padding:8px; border-radius:50%; transition:all .15s; display:flex; flex-shrink:0; }
  .fav-btn-lg:hover { color:var(--text-secondary); }
  .fav-btn-lg.active { color:#e11d48; }

  .progress-section { flex-shrink:0; padding:8px 0; }
  .progress-bar { position:relative; height:5px; background:rgba(255,255,255,0.1); border-radius:3px; cursor:pointer; margin-bottom:6px; }
  .progress-bar:hover { height:7px; }
  .progress-bg { position:absolute; inset:0; border-radius:3px; }
  .progress-filled { position:absolute; top:0; left:0; height:100%; background:var(--accent); border-radius:3px; transition:width .1s linear; }
  .progress-dot { position:absolute; top:50%; width:14px; height:14px; background:var(--accent); border-radius:50%; transform:translate(-50%,-50%); opacity:0; transition:opacity .15s; }
  .progress-bar:hover .progress-dot { opacity:1; }
  .time-labels { display:flex; justify-content:space-between; font-size:11px; color:var(--text-secondary); font-variant-numeric:tabular-nums; }

  .controls-row { display:flex; align-items:center; justify-content:center; gap:20px; flex-shrink:0; padding:8px 0; }
  .ctrl-btn { background:none; border:none; color:var(--text-primary); cursor:pointer; padding:8px; border-radius:50%; display:flex; align-items:center; justify-content:center; transition:all .15s; }
  .ctrl-btn:hover { color:var(--accent); transform:scale(1.05); }
  .play-btn-lg { background:var(--accent); border:none; color:white; width:64px; height:64px; border-radius:50%; cursor:pointer; display:flex; align-items:center; justify-content:center; transition:all .15s; box-shadow:0 4px 20px rgba(225,29,72,0.4); }
  .play-btn-lg:hover { background:var(--accent-hover); transform:scale(1.05); box-shadow:0 6px 30px rgba(225,29,72,0.5); }
  .play-btn-lg:active { transform:scale(0.95); }
  .play-btn-lg.loading { animation:pulse-btn 1s ease-in-out infinite; }
  .sp-lg { animation:spin .8s linear infinite; }
  .mode-btn { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:8px; border-radius:50%; display:flex; align-items:center; justify-content:center; transition:all .15s; }
  .mode-btn:hover { color:var(--text-primary); }
  .mode-btn.active { color:var(--accent); }
  .repeat-one { position:absolute; top:0; left:50%; transform:translateX(-50%); font-size:9px; font-weight:700; color:var(--accent); }

  .volume-row { display:flex; align-items:center; justify-content:center; gap:10px; flex-shrink:0; padding:4px 0; }
  .vol-icon { background:none; border:none; color:var(--text-muted); cursor:pointer; padding:4px; border-radius:50%; display:flex; align-items:center; justify-content:center; transition:color .15s; }
  .vol-icon:hover { color:var(--text-primary); }
  .vol-slider { overflow:hidden; width:0; transition:width .2s ease; }
  .vol-slider.expanded { width:120px; }
  .vol-track { position:relative; height:4px; background:rgba(255,255,255,0.1); border-radius:2px; cursor:pointer; }
  .vol-fill { height:100%; background:var(--text-secondary); border-radius:2px; transition:width .05s; }

  @keyframes spin-slow { from { transform:rotate(0deg); } to { transform:rotate(360deg); } }
  @keyframes spin { to { transform:rotate(360deg); } }
  @keyframes pulse-btn { 0%,100% { box-shadow:0 4px 20px rgba(225,29,72,0.4); } 50% { box-shadow:0 4px 40px rgba(225,29,72,0.2); } }
</style>
