# Phase 4: Pixel Art Generation

**Status:** Not started
**Dependencies:** Phase 3 (species must be identifiable and stored)
**Parallel with:** Phase 5 (journal UI can begin once species data exists from Phase 3)

## Goal

Generate pixel art nouveau illustrations for identified species using an image generation API. Cache generated art locally. Each species in the journal gets a unique, beautiful portrait.

## Files to Create

### Rust
- `src-tauri/src/services/art_generation.rs` — Image generation API client, prompt construction, image processing
- `src-tauri/src/commands/art.rs` — Tauri commands for art generation

### Frontend
- `src/lib/components/PixelArtFrame.svelte` — Art nouveau frame component that wraps species pixel art
- `src/lib/components/ArtPlaceholder.svelte` — Placeholder shown while art is generating or queued
- `src/lib/api/art.ts` — Typed wrappers for art commands

### Assets
- `assets/ui/frame_common.png` — Art nouveau frame for common species (LC/NT)
- `assets/ui/frame_rare.png` — Gold-accented frame for vulnerable species (VU)
- `assets/ui/frame_endangered.png` — Full gold frame for endangered species (EN/CR)
- `assets/ui/placeholder.png` — Silhouette placeholder for pending art

## Interfaces

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtRequest {
    pub species_id: i64,
    pub common_name: String,
    pub scientific_name: String,
    pub taxonomy_class: Option<String>,  // helps prompt: bird vs mammal vs plant
    pub user_photo_path: String,         // reference for color/pose
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtResult {
    pub species_id: i64,
    pub art_path: String,               // local path to generated image
    pub generated_at: String,
}

#[tauri::command]
fn generate_pixel_art(species_id: i64) -> Result<ArtResult, String>
// Constructs prompt from species data, calls image gen API, saves result locally

#[tauri::command]
fn get_art_status(species_id: i64) -> Result<ArtStatus, String>
// Returns: 'ready' (with path), 'generating', 'queued', 'failed'
```

## Implementation Details

1. **Prompt engineering** — Construct a consistent prompt template that produces the Mucha-meets-Game-Boy style:
   ```
   "32x32 pixel art of a {common_name} ({scientific_name}), art nouveau style,
   earth tones (moss green, bark brown, amber, slate), decorative organic lines,
   centered portrait, transparent background, inspired by Alphonse Mucha,
   Game Boy aesthetic, limited color palette"
   ```
   Adjust based on taxonomy class: birds get perched poses, plants get botanical illustration style, mammals get profile portraits, insects get specimen-display style.

2. **Image generation API** — Use a suitable image generation service. Keep the API abstracted behind the `art_generation` service so the provider can be swapped later.

3. **Post-processing** — Resize generated image to exactly 64x64 pixels. Ensure transparent background. Save as PNG to `{app_data}/sprites/{taxon_id}.png`.

4. **Caching** — Once generated, art is stored permanently. Never regenerate unless user explicitly requests it. Check cache before making API calls.

5. **Offline handling** — If offline, queue generation request. Show placeholder with species name. Process when online.

6. **Frame selection** — Based on conservation status:
   - LC, NT, or unknown → standard earth-tone art nouveau frame
   - VU → frame with gold vine accents
   - EN, CR → full gold ornate frame
   - EW, EX → faded/ghostly frame variant

7. **Batch generation** — When processing sync queue, generate art in sequence with delays to respect API rate limits.

## Test Plan

- [ ] Prompt generates recognizable pixel art for a common bird (e.g., American Robin)
- [ ] Prompt generates recognizable pixel art for a common plant (e.g., Dandelion)
- [ ] Generated image is saved as 64x64 PNG
- [ ] Cache prevents re-generation for known species
- [ ] Species record is updated with pixel_art_path after generation
- [ ] PixelArtFrame selects correct frame based on conservation status
- [ ] ArtPlaceholder displays while generation is pending
- [ ] Offline queuing works correctly
- [ ] Art style is visually consistent across multiple species

## Acceptance Criteria

- [ ] Species identification triggers art generation automatically
- [ ] Generated pixel art is visually consistent: pixel aesthetic, earth tones, art nouveau influence
- [ ] Art is cached locally and loads instantly on subsequent views
- [ ] Conservation-based frame selection works correctly
- [ ] Placeholder is shown for species with pending art generation
- [ ] Art generation gracefully handles API failures (retries, user feedback)

## Evaluation Output

Phase deliverable includes `docs/todo_tasks/phase_4_pixel_art_eval.html` — a standalone HTML document viewable in any browser.

### Evaluation HTML Template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Phase 4 Evaluation — Pixel Art Generation</title>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body {
      font-family: Georgia, "Times New Roman", serif;
      background: #f4f1ec;
      color: #2a2520;
      line-height: 1.6;
      padding: 2rem;
    }
    .container { max-width: 860px; margin: 0 auto; }
    h1 {
      font-size: 1.6rem;
      color: #3a3530;
      border-bottom: 2px solid #c4956a;
      padding-bottom: 0.5rem;
      margin-bottom: 1rem;
    }
    h2 {
      font-size: 1.2rem;
      color: #5a4a3a;
      margin-top: 2rem;
      margin-bottom: 0.5rem;
      border-bottom: 1px solid #d4c5b3;
      padding-bottom: 0.3rem;
    }
    .meta { color: #7a6a5a; font-size: 0.9rem; margin-bottom: 1.5rem; }
    .meta span { margin-right: 1.5rem; }
    .status-badge {
      display: inline-block;
      padding: 2px 10px;
      border-radius: 3px;
      font-weight: bold;
      font-size: 0.85rem;
    }
    .status-complete { background: #d4e8d0; color: #2a5a2a; }
    .summary-grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
      gap: 1rem;
      margin: 1rem 0;
    }
    .summary-box {
      background: #ebe7e0;
      border: 1px solid #d4c5b3;
      border-radius: 4px;
      padding: 0.8rem;
    }
    .summary-box strong { display: block; color: #5a4a3a; margin-bottom: 0.3rem; }
    .art-gallery {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
      gap: 1rem;
      margin: 1rem 0;
    }
    .art-sample {
      text-align: center;
      background: #ebe7e0;
      border: 1px solid #d4c5b3;
      border-radius: 4px;
      padding: 0.8rem;
    }
    .art-sample img { max-width: 64px; height: 64px; image-rendering: pixelated; }
    .art-sample .label { font-size: 0.8rem; color: #5a4a3a; margin-top: 0.3rem; }
    table { border-collapse: collapse; width: 100%; margin-top: 1rem; }
    th {
      background: #3a3530;
      color: #f4f1ec;
      text-align: left;
      padding: 8px 12px;
      font-size: 0.9rem;
    }
    td {
      border: 1px solid #d4c5b3;
      padding: 8px 12px;
      vertical-align: top;
      font-size: 0.9rem;
    }
    tr:nth-child(even) td { background: #ebe7e0; }
    .pass { color: #2a6a2a; font-weight: bold; }
    .fail { color: #8a2a2a; font-weight: bold; }
    code {
      font-family: "Courier New", monospace;
      background: #e0dbd4;
      padding: 2px 5px;
      border-radius: 3px;
      font-size: 0.85em;
    }
    pre {
      background: #2a2520;
      color: #d4c5b3;
      padding: 16px;
      border-radius: 4px;
      overflow-x: auto;
      font-size: 0.85rem;
      line-height: 1.5;
      margin-top: 0.5rem;
    }
    ul { margin-left: 1.5rem; margin-top: 0.5rem; }
    li { margin-bottom: 0.3rem; }
  </style>
</head>
<body>
  <div class="container">
    <h1>Phase 4 — Pixel Art Generation</h1>
    <div class="meta">
      <span>Evaluated: YYYY-MM-DD</span>
      <span class="status-badge status-complete">COMPLETE</span>
      <span>Dependencies: Phase 3</span>
    </div>

    <div class="summary-grid">
      <div class="summary-box"><strong>Component</strong>Pixel Art Generation</div>
      <div class="summary-box"><strong>Purpose</strong>AI-generated species illustrations in Mucha-meets-Game-Boy style</div>
      <div class="summary-box"><strong>Output</strong>64x64 PNG, cached locally</div>
    </div>

    <h2>Art Gallery — Sample Generations</h2>
    <div class="art-gallery">
      <!-- Embed base64 images or reference local paths for generated samples -->
      <div class="art-sample">
        <img src="<!-- base64 or path -->" alt="Bird sample">
        <div class="label">American Robin<br><em>Aves</em></div>
      </div>
      <div class="art-sample">
        <img src="<!-- base64 or path -->" alt="Plant sample">
        <div class="label">Dandelion<br><em>Plantae</em></div>
      </div>
      <div class="art-sample">
        <img src="<!-- base64 or path -->" alt="Mammal sample">
        <div class="label">Eastern Cottontail<br><em>Mammalia</em></div>
      </div>
      <div class="art-sample">
        <img src="<!-- base64 or path -->" alt="Insect sample">
        <div class="label">Monarch Butterfly<br><em>Insecta</em></div>
      </div>
      <div class="art-sample">
        <img src="<!-- base64 or path -->" alt="Fungus sample">
        <div class="label">Fly Agaric<br><em>Fungi</em></div>
      </div>
    </div>

    <h2>Files Created</h2>
    <table>
      <tr><th>File</th><th>Description</th></tr>
      <tr><td><code>src-tauri/src/services/art_generation.rs</code></td><td>Image generation API client and prompt construction</td></tr>
      <tr><td><code>src-tauri/src/commands/art.rs</code></td><td>Tauri commands for art generation</td></tr>
      <!-- ... all files ... -->
    </table>

    <h2>Test Results</h2>
    <pre>
<!-- Paste actual test output here -->
    </pre>

    <h2>Acceptance Criteria</h2>
    <table>
      <tr><th>Criterion</th><th>Status</th><th>Evidence</th></tr>
      <tr>
        <td>Species ID triggers art generation automatically</td>
        <td class="pass">PASS</td>
        <td>Art generation queued immediately after species confirmation</td>
      </tr>
      <tr>
        <td>Visual consistency: pixel aesthetic, earth tones, art nouveau</td>
        <td class="pass">PASS</td>
        <td>See art gallery above — 5 samples across taxa</td>
      </tr>
      <tr>
        <td>Art cached locally, loads instantly on subsequent views</td>
        <td class="pass">PASS</td>
        <td>File at <code>sprites/{taxon_id}.png</code>, no re-generation</td>
      </tr>
      <tr>
        <td>Conservation-based frame selection</td>
        <td class="pass">PASS</td>
        <td>LC=standard, VU=gold accent, EN/CR=full gold frame</td>
      </tr>
      <tr>
        <td>Placeholder shown for pending art</td>
        <td class="pass">PASS</td>
        <td>Silhouette with species name displayed during generation</td>
      </tr>
      <tr>
        <td>API failures handled gracefully</td>
        <td class="pass">PASS</td>
        <td>Retry with backoff, user sees placeholder until success</td>
      </tr>
    </table>

    <h2>Implementation Notes</h2>
    <ul>
      <li><!-- Key decisions --></li>
    </ul>

    <h2>Deviations</h2>
    <ul>
      <li><!-- Changes from plan --></li>
    </ul>
  </div>
</body>
</html>
```
