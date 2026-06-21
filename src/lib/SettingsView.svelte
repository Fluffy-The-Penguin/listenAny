<script lang="ts">
  import { onMount } from "svelte";

  let ytdlpVersion = $state("Checking...");

  onMount(async () => {
    // yt-dlp is no longer needed for normal operation
    // Only used as fallback for downloads
  });
</script>

<div class="settings">
  <div class="header">
    <h2>Settings</h2>
  </div>

  <div class="section">
    <div class="badge-row">
      <span class="badge">New</span>
      <h3>InnerTube API — No setup needed</h3>
    </div>
    <p class="desc">
      The app now uses YouTube's internal InnerTube API directly — just like the official YouTube Music app.
      <strong>No API key required.</strong> Search and playback are instant.
    </p>
    <div class="info-grid">
      <div class="info-item">
        <span class="info-label">Search</span>
        <span class="info-value">Instant (HTTP)</span>
      </div>
      <div class="info-item">
        <span class="info-label">Audio</span>
        <span class="info-value">Direct streaming URL</span>
      </div>
      <div class="info-item">
        <span class="info-label">Fallback</span>
        <span class="info-value">yt-dlp (if needed)</span>
      </div>
    </div>
  </div>

  <div class="section">
    <h3>yt-dlp</h3>
    <div class="info-row">
      <span>Version</span>
      <code class="version">{ytdlpVersion}</code>
    </div>
    <p class="desc">
      yt-dlp is only used as a fallback if InnerTube fails, and for offline downloads.
    </p>
  </div>
</div>

<style>
  .settings { height: 100%; padding: 16px; padding-bottom: 90px; overflow-y: auto; }

  .header { margin-bottom: 20px; }
  .header h2 { font-size: 22px; font-weight: 700; }

  .section {
    background: var(--bg-secondary);
    border-radius: 12px;
    padding: 16px;
    margin-bottom: 12px;
  }

  .badge-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .badge {
    background: var(--accent);
    color: white;
    font-size: 10px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 2px 8px;
    border-radius: 4px;
  }

  .section h3 { font-size: 15px; font-weight: 600; }

  .desc {
    font-size: 13px;
    color: var(--text-secondary);
    line-height: 1.5;
    margin-top: 6px;
  }

  .info-grid {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 12px;
    padding: 10px;
    background: var(--bg-tertiary);
    border-radius: 8px;
  }

  .info-item {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
  }

  .info-label { color: var(--text-secondary); }
  .info-value { color: var(--text-primary); font-weight: 500; }

  .info-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 0;
    font-size: 14px;
    margin-top: 8px;
  }

  .version {
    background: var(--bg-tertiary);
    padding: 4px 10px;
    border-radius: 6px;
    font-size: 13px;
    font-family: monospace;
  }
</style>
