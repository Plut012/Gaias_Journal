# Phase 2: Camera & Photo Capture

**Status:** Not started
**Dependencies:** Phase 1 (scaffold must build and database must initialize)
**Parallel with:** None

## Goal

Capture photos using the device camera, tag them with GPS coordinates and timestamp, and store them locally. The core "see it, snap it" interaction.

## Files to Create

### Rust
- `src-tauri/src/services/camera.rs` — Camera capture service (Tauri camera plugin integration)
- `src-tauri/src/services/location.rs` — GPS location service
- `src-tauri/src/services/mod.rs` — Services module declaration
- `src-tauri/src/commands/capture.rs` — Tauri commands for photo capture flow
- `src-tauri/src/commands/mod.rs` — Commands module declaration

### Frontend
- `src/lib/components/CameraView.svelte` — Full-screen camera viewfinder with capture button
- `src/lib/components/PhotoPreview.svelte` — Post-capture preview with confirm/retake
- `src/lib/stores/capture.ts` — Capture state store (photo data, location, status)
- `src/lib/api/capture.ts` — Typed wrappers for capture commands
- `src/routes/capture/+page.svelte` — Camera capture page/route
- `src/lib/utils/season.ts` — Determine season from timestamp and hemisphere

## Interfaces

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoData {
    pub file_path: String,      // local path to saved photo
    pub timestamp: String,       // ISO 8601
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
    pub accuracy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureResult {
    pub photo: PhotoData,
    pub location: Option<GeoLocation>,
    pub season: String,
}

#[tauri::command]
fn capture_photo() -> Result<PhotoData, String>

#[tauri::command]
fn get_location() -> Result<GeoLocation, String>

#[tauri::command]
fn save_capture(photo: PhotoData, location: Option<GeoLocation>) -> Result<i64, String>
// Returns: pending observation ID (species not yet identified)
```

```typescript
// src/lib/utils/season.ts
function getSeason(timestamp: Date, latitude: number): Season
// Handles hemisphere inversion: southern hemisphere seasons are offset by 6 months
```

## Implementation Details

1. **Camera access** — Use Tauri's camera plugin (`@tauri-apps/plugin-camera`) or the web Camera API as fallback. Prefer rear camera. Save photos as JPEG to app data directory.

2. **Photo storage** — Save to `{app_data}/photos/{timestamp}_{uuid}.jpg`. Keep originals at reasonable resolution (max 2048px longest side) to balance quality and storage.

3. **GPS tagging** — Request location at capture time using Tauri geolocation plugin. Handle permission denial gracefully — location is optional, photo is not.

4. **Season calculation** — Derive from month + latitude (inverted for southern hemisphere). Astronomical seasons, not meteorological: spring = Mar 20, summer = Jun 21, autumn = Sep 22, winter = Dec 21.

5. **Pending observation** — Save a partial observation record (photo + location + timestamp) with `species_id = NULL`. Species gets filled in during Phase 3 identification.

6. **UX flow** — Capture page is the app's primary entry point. Big circular capture button, minimal UI. After capture, show preview with "Identify" (proceeds to Phase 3 flow) and "Retake" options.

## Test Plan

- [ ] Camera opens and displays viewfinder on device
- [ ] Photo captures and saves to local filesystem
- [ ] Saved photo is at correct resolution (max 2048px)
- [ ] GPS coordinates are captured when permission is granted
- [ ] App handles GPS permission denial without crashing
- [ ] Season is correctly calculated for northern hemisphere dates
- [ ] Season is correctly calculated for southern hemisphere dates (inverted)
- [ ] Pending observation is saved to SQLite with NULL species_id
- [ ] PhotoPreview displays captured image correctly
- [ ] Retake returns to camera viewfinder
- [ ] Multiple rapid captures don't corrupt data

## Acceptance Criteria

- [ ] User can open camera, take a photo, and see it in preview
- [ ] Photo is saved locally and persists across app restarts
- [ ] Location is captured and stored with the photo (when permitted)
- [ ] Season is correctly derived from timestamp and location
- [ ] A pending observation record exists in SQLite after capture
- [ ] Camera UI is minimal: viewfinder + capture button + back

## Evaluation Output

Phase deliverable includes `docs/todo_tasks/phase_2_camera_eval.html` — a standalone HTML document viewable in any browser.

### Evaluation HTML Template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Phase 2 Evaluation — Camera & Photo Capture</title>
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
    <h1>Phase 2 — Camera & Photo Capture</h1>
    <div class="meta">
      <span>Evaluated: YYYY-MM-DD</span>
      <span class="status-badge status-complete">COMPLETE</span>
      <span>Dependencies: Phase 1</span>
    </div>

    <div class="summary-grid">
      <div class="summary-box"><strong>Component</strong>Camera & Photo Capture</div>
      <div class="summary-box"><strong>Purpose</strong>Capture photos, tag with GPS/timestamp, store locally</div>
      <div class="summary-box"><strong>Native APIs</strong>Camera, Geolocation, Filesystem</div>
    </div>

    <h2>Files Created</h2>
    <table>
      <tr><th>File</th><th>Description</th></tr>
      <tr><td><code>src-tauri/src/services/camera.rs</code></td><td>Camera capture service</td></tr>
      <tr><td><code>src-tauri/src/services/location.rs</code></td><td>GPS location service</td></tr>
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
        <td>User can open camera, take photo, see preview</td>
        <td class="pass">PASS</td>
        <td>Camera viewfinder opens, capture button works, preview displays</td>
      </tr>
      <tr>
        <td>Photo saved locally, persists across restarts</td>
        <td class="pass">PASS</td>
        <td>File at <code>{app_data}/photos/</code>, survives app restart</td>
      </tr>
      <tr>
        <td>GPS location captured and stored</td>
        <td class="pass">PASS</td>
        <td>Latitude/longitude recorded with photo when permitted</td>
      </tr>
      <tr>
        <td>Season correctly derived from timestamp and location</td>
        <td class="pass">PASS</td>
        <td>Northern/southern hemisphere inversion verified</td>
      </tr>
      <tr>
        <td>Pending observation record in SQLite</td>
        <td class="pass">PASS</td>
        <td>Row with <code>species_id = NULL</code> after capture</td>
      </tr>
      <tr>
        <td>Camera UI is minimal</td>
        <td class="pass">PASS</td>
        <td>Viewfinder + capture button + back only</td>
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
