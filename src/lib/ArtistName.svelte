<script lang="ts">
  import { findArtistId } from "./api";
  import { currentView, currentBrowseId } from "./stores";

  let { artist, artistId, artists }: {
    artist?: string;
    artistId?: string | null;
    artists?: Array<{ name: string; id: string | null }>;
  } = $props();

  // If artists array provided, use it directly. Otherwise split the string.
  const artistList: Array<{ name: string; id: string | null }> = $derived.by(() => {
    if (artists && artists.length > 0) {
      return artists;
    }
    const sep = /\s*(?:ft\.|feat\.?|featuring|&|,|\bx\b)\s+/i;
    const parts = (artist || "").split(sep).map(s => s.trim()).filter(Boolean);
    if (parts.length === 0) return [{ name: artist || "", id: artistId ?? null }];
    return parts.map((name, i) => ({ name, id: i === 0 ? (artistId ?? null) : null }));
  });

  async function handleClick(entry: { name: string; id: string | null }, index: number) {
    // If we have a direct ID, use it (instant)
    if (entry.id) {
      currentBrowseId.set(entry.id);
      currentView.set("browse");
      return;
    }
    // Otherwise try Rust cached lookup
    try {
      const found = await findArtistId(entry.name);
      if (found) {
        currentBrowseId.set(found);
        currentView.set("browse");
      }
    } catch {}
  }
</script>

<span class="artist-wrap">
  {#each artistList as entry, i}
    {#if i > 0}<span class="artist-sep">, </span>{/if}
    <span class="artist-link" role="button" tabindex="0"
      onclick={(e) => { e.stopPropagation(); handleClick(entry, i); }}
      onkeydown={(e) => { if (e.key === 'Enter') handleClick(entry, i); }}
    >{entry.name}</span>
  {/each}
</span>

<style>
  .artist-wrap { display:inline; }
  .artist-link { background:none; border:none; color:var(--text-secondary); cursor:pointer; padding:0; font-size:inherit; transition:color .15s; display:inline; }
  .artist-link:hover { color:var(--accent); text-decoration:underline; }
  .artist-sep { color:var(--text-muted); }
</style>
