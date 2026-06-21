<script lang="ts">
  import { playlists, currentView, selectedPlaylistId } from "./stores";
  import { createPlaylist, deletePlaylist } from "./api";

  let list = $derived($playlists);
  let showCreate = $state(false);
  let newName = $state("");

  async function handleCreate() {
    if (!newName.trim()) return;
    try {
      const p = await createPlaylist(newName.trim());
      playlists.update(pl => [...pl, p]);
      newName = ""; showCreate = false;
    } catch (e) { console.error(e); }
  }

  async function handleDelete(id: number) {
    try { await deletePlaylist(id); playlists.update(pl => pl.filter(p => p.id !== id)); }
    catch (e) { console.error(e); }
  }

  function openPlaylist(id: number) {
    selectedPlaylistId.set(id);
    currentView.set("playlist");
  }

</script>

<div class="library">
  <div class="header">
    <h2>Your Library</h2>
  </div>

  <!-- Playlists -->
  <section class="section">
    <div class="section-header">
      <h3>Playlists</h3>
      <button class="create-btn" onclick={() => showCreate = !showCreate}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 5v14M5 12h14"/></svg>
        New
      </button>
    </div>

    {#if showCreate}
      <div class="create-form">
        <input type="text" placeholder="Playlist name..." bind:value={newName}
          onkeydown={(e) => { if (e.key === 'Enter') handleCreate(); if (e.key === 'Escape') { showCreate = false; newName = ''; } }} />
        <div class="form-actions">
          <button class="btn-secondary" onclick={() => { showCreate = false; newName = ''; }}>Cancel</button>
          <button class="btn-primary" onclick={handleCreate} disabled={!newName.trim()}>Create</button>
        </div>
      </div>
    {/if}

    {#if list.length === 0}
      <div class="empty">
        <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
          <path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>
        </svg>
        <p>No playlists yet</p>
      </div>
    {:else}
      <div class="playlist-grid">
        {#each list as pl}
          <div class="pl-card" onclick={() => openPlaylist(pl.id)} onkeydown={(e) => e.key === 'Enter' && openPlaylist(pl.id)} role="button" tabindex="0">
            <div class="pl-cover">
              {#if pl.songs.length > 0}
                <div class="pl-cover-grid">
                  {#each pl.songs.slice(0, 4) as s, i}
                    <img src={s.thumbnail} alt="" class="pl-cover-img" class:span2={i === 0 && pl.songs.length === 1} />
                  {/each}
                </div>
              {:else}
                <div class="pl-no-cover">
                  <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>
                  </svg>
                </div>
              {/if}
            </div>
            <p class="pl-name">{pl.name}</p>
            <p class="pl-meta">{pl.songs.length} song{pl.songs.length !== 1 ? 's' : ''}</p>
            <button class="pl-delete" onclick={(e) => { e.stopPropagation(); handleDelete(pl.id); }} aria-label="Delete">
              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
              </svg>
            </button>
          </div>
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .library { height:100%; display:flex; flex-direction:column; padding-bottom:80px; }

  .header { padding:16px 16px 4px; }
  .header h2 { font-size:22px; font-weight:700; }

  .section { margin-bottom:16px; }
  .section-header { display:flex; align-items:center; justify-content:space-between; padding:8px 16px; }
  .section-header h3 { font-size:15px; font-weight:600; display:flex; align-items:center; gap:6px; }

  .create-btn { display:flex; align-items:center; gap:4px; background:none; border:1px solid var(--border); color:var(--text-secondary); padding:6px 12px; border-radius:8px; font-size:13px; cursor:pointer; transition:all .15s; }
  .create-btn:hover { border-color:var(--accent); color:var(--text-primary); }

  .create-form { margin:0 16px 12px; padding:12px; background:var(--bg-secondary); border-radius:10px; display:flex; flex-direction:column; gap:10px; }
  .create-form input { background:var(--bg-tertiary); border:1px solid var(--border); color:var(--text-primary); padding:10px 12px; border-radius:8px; font-size:14px; outline:none; }
  .create-form input:focus { border-color:var(--accent); }
  .form-actions { display:flex; justify-content:flex-end; gap:8px; }
  .btn-secondary, .btn-primary { padding:6px 14px; border-radius:6px; font-size:13px; cursor:pointer; border:none; }
  .btn-secondary { background:var(--bg-tertiary); color:var(--text-secondary); }
  .btn-primary { background:var(--accent); color:white; }
  .btn-primary:disabled { opacity:0.5; cursor:not-allowed; }

  .empty { display:flex; flex-direction:column; align-items:center; gap:6px; padding:40px; color:var(--text-secondary); }
  .empty p { font-size:14px; }

  .playlist-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(155px,1fr)); gap:12px; padding:0 16px; }
  .pl-card { background:var(--bg-secondary); border:none; color:inherit; border-radius:10px; padding:10px; cursor:pointer; text-align:left; position:relative; transition:background .15s; }
  .pl-card:hover { background:var(--bg-tertiary); }
  .pl-cover { width:100%; aspect-ratio:1; border-radius:6px; overflow:hidden; margin-bottom:8px; }
  .pl-cover-grid { display:grid; grid-template-columns:1fr 1fr; grid-template-rows:1fr 1fr; gap:1px; width:100%; height:100%; }
  .pl-cover-img { width:100%; height:100%; object-fit:cover; }
  .pl-cover-img.span2 { grid-column:1/-1; grid-row:1/-1; }
  .pl-no-cover { width:100%; height:100%; background:var(--bg-tertiary); display:flex; align-items:center; justify-content:center; color:var(--text-muted); }
  .pl-name { font-size:13px; font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .pl-meta { font-size:11px; color:var(--text-secondary); margin-top:2px; }
  .pl-delete { position:absolute; top:6px; right:6px; background:rgba(0,0,0,0.5); border:none; color:var(--text-secondary); padding:4px; border-radius:4px; cursor:pointer; opacity:0; transition:opacity .2s; }
  .pl-card:hover .pl-delete { opacity:1; }
  .pl-delete:hover { color:var(--accent); }
</style>
