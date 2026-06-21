<script lang="ts">
  import { onMount } from "svelte";
  import { queue, queueIndex, currentView, selectedPlaylistId, playlists, searchQuery, playRequest, loadFavorites, currentBrowseId, pushNav, popNav } from "./lib/stores";
  import { searchSummary, searchFiltered, getPlaylists, loadQueue, saveQueue, removeFromPlaylist, searchHistoryGet, searchHistoryPush } from "./lib/api";
  import type { SearchResult, Song, BrowseSection, YTItem, SearchSummaryPage, SearchSummary } from "./lib/types";
  import HomeView from "./lib/HomeView.svelte";
  import SearchResults from "./lib/SearchResults.svelte";
  import PlayerBar from "./lib/PlayerBar.svelte";
  import NowPlaying from "./lib/NowPlaying.svelte";
  import FavoritesView from "./lib/FavoritesView.svelte";
  import LibraryView from "./lib/LibraryView.svelte";
  import PlaylistViewComponent from "./lib/PlaylistView.svelte";
  import BrowseView from "./lib/BrowseView.svelte";
  import SettingsView from "./lib/SettingsView.svelte";
  import ArtistName from "./lib/ArtistName.svelte";

  let searchInput = $state("");
  let searchResults = $state<SearchSummaryPage | null>(null);
  let searchFilteredItems = $state<YTItem[] | null>(null);
  let loading = $state(false);
  let searchInputEl: HTMLInputElement | undefined = $state(undefined);
  let searchHistory = $state<string[]>([]);
  let activeFilter = $state("all");

  const filters = [
    { id: "all", label: "All" }, { id: "songs", label: "Songs" }, { id: "videos", label: "Videos" },
    { id: "albums", label: "Albums" }, { id: "artists", label: "Artists" }, { id: "playlists", label: "Playlists" },
  ];

  let view = $derived($currentView);
  let allPlaylists = $derived($playlists);
  let selPlaylistId = $derived($selectedPlaylistId);
  let selectedPlaylist = $derived(allPlaylists.find(p => p.id === selPlaylistId) || null);

  function handleYTItemClick(item: YTItem) {
    switch (item.type) {
      case "Song":
        playSearchResult({ id: item.id, title: item.title, artist: item.artists.map(a => a.name).join(", "), artist_id: item.artists[0]?.id ?? null, duration: item.duration, thumbnail: item.thumbnail, url: `https://youtube.com/watch?v=${item.id}` });
        break;
      case "Album": goToBrowse(item.browse_id); break;
      case "Artist": goToBrowse(item.id); break;
      case "Playlist": goToBrowse(item.id); break;
    }
  }

  function doFilter(f: string) {
    activeFilter = f;
    if (!searchInput.trim()) return;
    loading = true;
    if (f === "all") {
      searchSummary(searchInput.trim()).then(r => { searchResults = r; searchFilteredItems = null; }).catch(() => { searchResults = null; }).then(() => loading = false);
    } else {
      searchFiltered(searchInput.trim(), f).then(r => { searchFilteredItems = r.items; searchResults = null; }).catch(() => { searchFilteredItems = null; }).then(() => loading = false);
    }
  }

  onMount(async () => {
    try { playlists.set(await getPlaylists()); await loadFavorites(); const q = await loadQueue(); if (q.length > 0) queue.set(q); } catch (e) { console.error(e); }
    searchHistoryGet().then(h => searchHistory = h).catch(() => {});
    // Check for updates
    import("@tauri-apps/plugin-updater").then(({ check }) =>
      check().then(update => {
        if (update?.available) {
          update.downloadAndInstall().then(() => location.reload()).catch(() => {});
        }
      }).catch(() => {})
    ).catch(() => {});
  });

  onMount(() => {
    function handle(e: KeyboardEvent) { if ((e.ctrlKey || e.metaKey) && e.key === "k") { e.preventDefault(); goToSearch(); } }
    document.addEventListener("keydown", handle);
    return () => document.removeEventListener("keydown", handle);
  });

  $effect(() => { if (view === "search" && searchInputEl) setTimeout(() => searchInputEl?.focus(), 100); });

  let debounce: ReturnType<typeof setTimeout>;
  function onSearch() {
    clearTimeout(debounce);
    if (!searchInput.trim()) { searchResults = null; searchFilteredItems = null; loading = false; return; }
    loading = true;
    debounce = setTimeout(async () => {
      try {
        if (activeFilter === "all") {
          searchResults = await searchSummary(searchInput.trim());
          searchFilteredItems = null;
        } else {
          const r = await searchFiltered(searchInput.trim(), activeFilter);
          searchFilteredItems = r.items;
          searchResults = null;
        }
      } catch { searchResults = null; searchFilteredItems = null; }
      loading = false;
    }, 400);
  }

  async function saveHistory(q: string) {
    if (!q.trim()) return;
    await searchHistoryPush(q.trim()).catch(() => {});
    searchHistory = [q.trim(), ...searchHistory.filter(h => h !== q.trim())].slice(0, 20);
  }

  function doSearch(q: string) {
    searchInput = q; activeFilter = "all"; loading = true; searchResults = null; searchFilteredItems = null;
    saveHistory(q);
    searchSummary(q).then(r => searchResults = r).catch(() => {}).then(() => loading = false);
  }

  function clearSearch() { searchInput = ""; searchResults = null; searchFilteredItems = null; }

  function playSearchResult(r: SearchResult) {
    saveHistory(r.title);
    const song: Song = { id: r.id, title: r.title, artist: r.artist, artist_id: r.artist_id ?? undefined, duration: r.duration, thumbnail: r.thumbnail, url: r.url, local_path: null };
    queue.update(q => { const idx = q.findIndex(s => s.id === song.id); if (idx >= 0) queueIndex.set(idx); else { queueIndex.set(q.length); return [...q, song]; } return q; });
    playRequest.set(song);
  }

  function playPlaylistSong(index: number) {
    if (!selectedPlaylist) return;
    const song = selectedPlaylist.songs[index];
    queue.set(selectedPlaylist.songs);
    queueIndex.set(index);
    playRequest.set(song);
  }

  async function handleRemoveFromPlaylist(videoId: string) {
    if (!selectedPlaylist) return;
    try {
      await removeFromPlaylist(selectedPlaylist.id, videoId);
      playlists.update(pl => pl.map(p => p.id === selectedPlaylist.id ? { ...p, songs: p.songs.filter(s => s.id !== videoId) } : p));
    } catch (e) { console.error(e); }
  }

  function goHome() { currentView.set("home"); selectedPlaylistId.set(null); searchInput = ""; searchResults = null; searchFilteredItems = null; }
  function goToFavorites() { currentView.set("favorites"); selectedPlaylistId.set(null); }
  function goToLibrary() { currentView.set("library"); selectedPlaylistId.set(null); }
  function goToSearch() { currentView.set("search"); selectedPlaylistId.set(null); }
  function goToSettings() { currentView.set("settings"); selectedPlaylistId.set(null); }
  function goToBrowse(id: string) { pushNav("browse", id); selectedPlaylistId.set(null); }

  // Helpers for YTItem display
  function getItemThumb(item: YTItem): string {
    return item.type === "Song" ? item.thumbnail : item.type === "Album" ? item.thumbnail : (item as any).thumbnail || "";
  }
  function getItemSub(item: YTItem): string {
    if (item.type === "Song") return item.artists.map(a => a.name).join(", ");
    if (item.type === "Album") return item.artists.map(a => a.name).join(", ");
    if (item.type === "Artist") return item.subscriber_count || "Artist";
    if (item.type === "Playlist") return item.author?.name || "";
    return "";
  }

  $effect(() => { const unsub = queue.subscribe(q => saveQueue(q).catch(() => {})); return unsub; });
</script>

<div class="app">
  <header class="top-bar">
    <div class="nav-tabs">
      <button class="nav-tab" class:active={view === "home"} onclick={goHome}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg> Home
      </button>
      <button class="nav-tab" class:active={view === "search"} onclick={goToSearch}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg> Search
      </button>
      <button class="nav-tab" class:active={view === "favorites"} onclick={goToFavorites}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/></svg> Favorites
      </button>
      <button class="nav-tab" class:active={view === "library" || view === "playlist"} onclick={goToLibrary}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg> Library
      </button>
      <button class="nav-tab settings-btn" class:active={view === "settings"} onclick={goToSettings} aria-label="Settings">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
      </button>
    </div>
  </header>

  <main class="content">
    {#key view}
      {#if view === "home"}
        <HomeView onBrowse={(id) => goToBrowse(id)} />
      {:else if view === "search"}
        <div class="search-section fade-in">
          <div class="search-bar">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="search-icon"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>
            <input type="text" placeholder="Search songs, artists..." bind:value={searchInput} oninput={onSearch} onkeydown={(e) => { if (e.key === 'Escape') clearSearch(); if (e.key === 'Enter' && searchInput.trim()) doSearch(searchInput.trim()); }} bind:this={searchInputEl} />
            {#if searchInput}<button class="clear-btn" aria-label="Clear" onclick={clearSearch}><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M18 6 6 18M6 6l12 12"/></svg></button>{/if}
          </div>

          {#if searchInput}
            <div class="filter-row">{#each filters as f}<button class="filter-chip" class:active={activeFilter === f.id} onclick={() => doFilter(f.id)}>{f.label}</button>{/each}</div>
          {/if}

          {#if !searchInput && searchHistory.length > 0}
            <div class="history-section">
              <div class="history-header"><h3>Recent searches</h3><button class="clear-history-btn" onclick={async () => { const { searchHistoryClear } = await import("./lib/api"); await searchHistoryClear(); searchHistory = []; }}>Clear</button></div>
              {#each searchHistory as q}
                <button class="history-item" onclick={() => doSearch(q)}><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/></svg>{q}</button>
              {/each}
            </div>
          {/if}

          {#if loading}
            <div class="search-loading"><div class="spinner"></div></div>
          {:else if searchFilteredItems}
            <div class="filtered-results">
              {#each searchFilteredItems as item}
                <button class="ytitem-row" onclick={() => handleYTItemClick(item)}>
                  <img src={getItemThumb(item)} alt="" class="ytitem-thumb" loading="lazy" onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' height='40' fill='%23222'%3E%3Crect width='40' height='40'/%3E%3C/svg%3E"; }} />
                  <div class="ytitem-info">
                    <p class="ytitem-title">{item.title}</p>
                    <p class="ytitem-sub">
                      {#if item.type === "Song" || item.type === "Album"}
                        <ArtistName artists={item.artists} />
                      {:else if item.type === "Playlist"}
                        {item.author?.name || ""}
                      {:else if item.type === "Artist"}
                        {item.subscriber_count || "Artist"}
                      {/if}
                    </p>
                  </div>
                </button>
              {/each}
            </div>
          {:else if searchResults?.summaries.length}
            {#each searchResults.summaries as section (section.title)}
              {#if section.items.length > 0}
                <section class="search-section-block">
                  <div class="section-header-row">
                    <h3 class="search-section-title">{section.title}</h3>
                    <button class="section-arrow" onclick={() => doFilter(section.title.toLowerCase())} aria-label="See all">
                      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m9 18 6-6-6-6"/></svg>
                    </button>
                  </div>
                  {#if section.title === "Albums" || section.title === "Playlists"}
                    <div class="search-carousel">
                      {#each section.items as item}
                        <button class="sc-card" onclick={() => handleYTItemClick(item)}>
                          <div class="sc-img-wrap">
                            <img src={getItemThumb(item)} alt="" class="sc-img" loading="lazy" onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='140' height='140' fill='%23222'%3E%3Crect width='140' height='140'/%3E%3C/svg%3E"; }} />
                            <span class="sc-play"><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg></span>
                          </div>
                          <p class="sc-title">{item.title}</p>
                          <p class="sc-sub">{getItemSub(item)}</p>
                        </button>
                      {/each}
                    </div>
                  {:else if section.title === "Artists"}
                    <div class="search-carousel">
                      {#each section.items as item}
                        <button class="sc-card artist-card" onclick={() => handleYTItemClick(item)}>
                          <div class="sc-avatar">
                            <img src={getItemThumb(item)} alt="" class="sc-img" loading="lazy" onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='120' height='120' fill='%23222'%3E%3Crect width='120' height='120'/%3E%3C/svg%3E"; }} />
                          </div>
                          <p class="sc-title">{item.title}</p>
                          {#if (item as any).subscriber_count}<p class="sc-sub">{(item as any).subscriber_count}</p>{/if}
                        </button>
                      {/each}
                    </div>
                  {:else}
                    <div class="section-items">
                      {#each section.items.slice(0, 5) as item}
                        <button class="ytitem-row" onclick={() => handleYTItemClick(item)}>
                          <img src={getItemThumb(item)} alt="" class="ytitem-thumb" loading="lazy" onerror={(e) => { (e.target as HTMLImageElement).src = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' height='40' fill='%23222'%3E%3Crect width='40' height='40'/%3E%3C/svg%3E"; }} />
                          <div class="ytitem-info">
                            <p class="ytitem-title">{item.title}</p>
                            <p class="ytitem-sub">
                              {#if item.type === "Song" || item.type === "Album"}
                                <ArtistName artists={item.artists} />
                              {:else if item.type === "Playlist"}
                                {item.author?.name || ""}
                              {:else if item.type === "Artist"}
                                {item.subscriber_count || "Artist"}
                              {/if}
                            </p>
                          </div>
                        </button>
                      {/each}
                    </div>
                  {/if}
                </section>
              {/if}
            {/each}
          {:else if searchInput && !loading}
            <div class="empty-search"><p>No results for "{searchInput}"</p></div>
          {/if}
        </div>
      {:else if view === "favorites"}
        <div class="fade-in"><FavoritesView /></div>
      {:else if view === "library"}
        <div class="fade-in"><LibraryView /></div>
      {:else if view === "browse"}
        <div class="fade-in">{#if $currentBrowseId}<BrowseView browseId={$currentBrowseId} />{/if}</div>
      {:else if view === "settings"}
        <div class="fade-in"><SettingsView /></div>
      {:else if view === "playlist" && selectedPlaylist}
        <div class="fade-in"><PlaylistViewComponent playlist={selectedPlaylist} onPlay={playPlaylistSong} onRemove={handleRemoveFromPlaylist} onBack={goToLibrary} /></div>
      {/if}
    {/key}
  </main>

  <PlayerBar /><NowPlaying />
</div>

<style>
  .app { height:100%; display:flex; flex-direction:column; background:var(--bg-primary); }
  .top-bar { background:var(--bg-primary); border-bottom:1px solid var(--border); padding:8px 16px; flex-shrink:0; }
  .nav-tabs { display:flex; gap:4px; }
  .nav-tab { display:flex; align-items:center; gap:6px; background:transparent; border:none; color:var(--text-secondary); padding:8px 14px; border-radius:8px; font-size:14px; font-weight:500; cursor:pointer; transition:all .15s; }
  .nav-tab:hover, .nav-tab.active { background:var(--bg-secondary); color:var(--text-primary); }
  .settings-btn { margin-left:auto; }
  .content { flex:1; overflow-y:auto; }
  .search-section { display:flex; flex-direction:column; overflow-y:auto; flex:1; }
  .search-bar { display:flex; align-items:center; gap:10px; margin:12px 16px; padding:10px 14px; background:var(--bg-secondary); border-radius:12px; border:1px solid var(--border); transition:border-color .15s,box-shadow .15s; }
  .search-bar:focus-within { border-color:var(--accent); box-shadow:0 0 0 3px rgba(225,29,72,0.15); }
  .search-icon { color:var(--text-secondary); flex-shrink:0; }
  .fade-in { animation:fadeIn .25s ease-out; }
  @keyframes fadeIn { from { opacity:0; transform:translateY(8px); } to { opacity:1; transform:translateY(0); } }
  .search-bar input { background:none; border:none; color:var(--text-primary); font-size:15px; outline:none; flex:1; min-width:0; }
  .clear-btn { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:2px; border-radius:50%; display:flex; flex-shrink:0; }
  .clear-btn:hover { color:var(--text-primary); }

  .history-section { padding:0 16px; margin-bottom:12px; }
  .history-header { display:flex; align-items:center; justify-content:space-between; margin-bottom:8px; }
  .history-header h3 { font-size:14px; font-weight:600; color:var(--text-secondary); }
  .clear-history-btn { background:none; border:none; color:var(--text-muted); font-size:12px; cursor:pointer; padding:4px 8px; border-radius:4px; }
  .clear-history-btn:hover { color:var(--text-secondary); }
  .history-item { display:flex; align-items:center; gap:8px; width:100%; padding:8px 10px; border:none; background:none; color:var(--text-secondary); font-size:13px; cursor:pointer; text-align:left; border-radius:6px; transition:background .15s; }
  .history-item:hover { background:var(--bg-secondary); color:var(--text-primary); }

  .search-section-block { margin-bottom:0; padding-top:12px; }
  .search-section-block:first-child { padding-top:0; }
  .section-header-row { display:flex; align-items:center; justify-content:space-between; padding:0 16px; margin-bottom:6px; }
  .search-section-title { font-size:15px; font-weight:700; }
  .section-arrow { background:none; border:none; color:var(--text-muted); cursor:pointer; padding:2px; display:flex; }
  .section-arrow:hover { color:var(--text-secondary); }
  .section-items { display:flex; flex-direction:column; }

  .search-carousel { display:flex; gap:10px; padding:0 16px 8px; overflow-x:auto; scroll-snap-type:x mandatory; -webkit-overflow-scrolling:touch; }
  .search-carousel::-webkit-scrollbar { height:0; }
  .sc-card { flex:0 0 140px; background:none; border:none; color:inherit; cursor:pointer; text-align:left; transition:all .15s; scroll-snap-align:start; }
  .sc-card:hover { box-shadow:0 4px 16px rgba(0,0,0,0.3); border-radius:8px; }
  .sc-card:hover .sc-play { opacity:1; }
  .sc-img-wrap { position:relative; width:140px; height:140px; border-radius:8px; overflow:hidden; margin-bottom:6px; background:var(--bg-tertiary); }
  .sc-img { width:100%; height:100%; object-fit:cover; display:block; }
  .sc-play { position:absolute; right:6px; bottom:6px; width:32px; height:32px; border-radius:50%; background:var(--accent); color:white; display:flex; align-items:center; justify-content:center; opacity:0; transition:opacity .2s; box-shadow:0 2px 8px rgba(0,0,0,0.4); }
  .sc-title { font-size:13px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; width:140px; }
  .sc-sub { font-size:11px; color:var(--text-secondary); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; width:140px; }

  .artist-card { text-align:center; flex:0 0 120px; }
  .sc-avatar { width:120px; height:120px; border-radius:50%; overflow:hidden; margin:0 auto 6px; background:var(--bg-tertiary); }
  .artist-card .sc-title { width:120px; }
  .artist-card .sc-sub { width:120px; }
  .section-result { display:flex; align-items:center; gap:10px; width:100%; padding:6px 16px; border:none; background:none; color:inherit; cursor:pointer; text-align:left; transition:background .15s; }
  .section-result:hover { background:var(--bg-secondary); }
  .sr-thumb { width:40px; height:40px; border-radius:4px; object-fit:cover; flex-shrink:0; }
  .sr-info { flex:1; min-width:0; }
  .sr-title { font-size:13px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .sr-artist { font-size:11px; color:var(--text-secondary); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }

  .filter-row { display:flex; gap:6px; padding:0 16px; margin-bottom:8px; overflow-x:auto; }
  .filter-row::-webkit-scrollbar { height:0; }
  .filter-chip { background:var(--bg-secondary); border:1px solid var(--border); color:var(--text-secondary); padding:6px 14px; border-radius:16px; font-size:13px; cursor:pointer; white-space:nowrap; transition:all .15s; flex-shrink:0; }
  .filter-chip:hover { border-color:var(--accent); color:var(--text-primary); }
  .filter-chip.active { background:var(--accent); border-color:var(--accent); color:white; }

  .search-loading { display:flex; justify-content:center; padding:40px; }
  .spinner { width:24px; height:24px; border:3px solid var(--bg-tertiary); border-top-color:var(--accent); border-radius:50%; animation:spin .6s linear infinite; }
  @keyframes spin { to { transform:rotate(360deg); } }

  .filtered-results { display:flex; flex-direction:column; padding-bottom:16px; }

  .ytitem-row { display:flex; align-items:center; gap:10px; width:100%; padding:6px 16px; border:none; background:none; color:inherit; cursor:pointer; text-align:left; transition:background .15s; }
  .ytitem-row:hover { background:var(--bg-secondary); }
  .ytitem-thumb { width:40px; height:40px; border-radius:4px; object-fit:cover; flex-shrink:0; background:var(--bg-tertiary); }
  .ytitem-info { flex:1; min-width:0; }
  .ytitem-title { font-size:13px; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .ytitem-sub { font-size:11px; color:var(--text-secondary); }
  .ytitem-type { font-size:10px; color:var(--text-muted); text-transform:uppercase; letter-spacing:0.5px; }

  .empty-search { text-align:center; padding:40px; color:var(--text-secondary); font-size:14px; }
</style>
