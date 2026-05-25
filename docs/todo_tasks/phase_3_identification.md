# Phase 3: Species Identification

**Status:** Not started
**Dependencies:** Phase 2 (camera capture must work, pending observations must exist)
**Parallel with:** Phase 4 can begin once this phase's API integration is working

## Goal

Send captured photos to the iNaturalist CV API for species identification. Present results to the user, allow confirmation, and store identified species in the database.

## Files to Create

### Rust
- `src-tauri/src/services/identification.rs` — iNaturalist API client, request/response handling
- `src-tauri/src/services/sync_queue.rs` — Offline queue management for API calls
- `src-tauri/src/commands/identify.rs` — Tauri commands for identification flow
- `src-tauri/src/db/species.rs` — Species CRUD operations
- `src-tauri/src/db/observation.rs` — Observation CRUD operations

### Frontend
- `src/lib/components/IdentifyResults.svelte` — Species match results list with confidence scores
- `src/lib/components/SpeciesCard.svelte` — Compact species info card (name, taxonomy, conservation status)
- `src/lib/stores/identify.ts` — Identification state store
- `src/lib/api/identify.ts` — Typed wrappers for identification commands
- `src/routes/identify/[id]/+page.svelte` — Identification results page for a pending observation

## Interfaces

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesMatch {
    pub taxon_id: i64,
    pub common_name: String,
    pub scientific_name: String,
    pub confidence: f64,            // 0.0 to 1.0
    pub taxonomy: Taxonomy,
    pub conservation_status: Option<String>,
    pub photo_url: Option<String>,  // reference photo from iNaturalist
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Taxonomy {
    pub kingdom: Option<String>,
    pub phylum: Option<String>,
    pub class: Option<String>,
    pub order: Option<String>,
    pub family: Option<String>,
    pub genus: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentificationResult {
    pub matches: Vec<SpeciesMatch>,  // top 5, sorted by confidence
    pub observation_id: i64,
}

#[tauri::command]
fn identify_species(observation_id: i64) -> Result<IdentificationResult, String>
// Reads photo from observation, sends to iNaturalist API, returns matches

#[tauri::command]
fn confirm_identification(observation_id: i64, taxon_id: i64) -> Result<Species, String>
// User confirms a match: creates/updates species record, links to observation

#[tauri::command]
fn queue_identification(observation_id: i64) -> Result<(), String>
// Queue for later processing when offline
```

## Implementation Details

1. **iNaturalist API** — Use the Computer Vision API endpoint. Send photo as multipart form data. Include GPS coordinates if available (improves accuracy by narrowing to local species). Parse response for top species matches with confidence scores.

2. **Offline handling** — If no network, add to `sync_queue` with action `'identify'` and the observation ID as payload. Show "Pending identification" state in UI. Process queue when connectivity returns.

3. **Species deduplication** — Before creating a species record, check if `taxon_id` already exists in local database. If so, link the observation to the existing species. This handles re-discovering a species you've already found.

4. **Confidence display** — Show top 5 matches. Highlight the top match if confidence > 0.85. Let user pick if the top match is wrong. If none match, allow manual entry (future phase) or re-photographing.

5. **Conservation data** — Extract IUCN status from iNaturalist response if available. Store on species record. Display with appropriate visual treatment (color-coded badge).

6. **Rate limiting** — iNaturalist API has rate limits. Implement exponential backoff on 429 responses. Cache responses to avoid re-identifying the same photo.

## Test Plan

- [ ] API call to iNaturalist succeeds with a test photo
- [ ] Top 5 matches are returned with confidence scores
- [ ] GPS coordinates improve identification accuracy (manual comparison)
- [ ] Species record is created in SQLite after confirmation
- [ ] Duplicate species (same taxon_id) reuses existing record
- [ ] Observation is updated with correct species_id after confirmation
- [ ] Offline detection correctly queues identification
- [ ] Queued identifications process when network returns
- [ ] Rate limiting handles 429 responses with backoff
- [ ] IdentifyResults component renders matches with names and confidence
- [ ] User can select a non-top match to override

## Acceptance Criteria

- [ ] Photo sent to iNaturalist returns species matches with > 0 results
- [ ] User can review matches and confirm the correct species
- [ ] Confirmed species is stored in database with full taxonomy
- [ ] Observation record is linked to the confirmed species
- [ ] Re-discovering a known species reuses the existing record (no duplicates)
- [ ] Offline state is handled: identification queued, user informed
- [ ] Conservation status is stored when available

## Evaluation Output

Phase deliverable includes `docs/todo_tasks/phase_3_identification_eval.html` — a standalone HTML document viewable in any browser.

### Evaluation HTML Template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Phase 3 Evaluation — Species Identification</title>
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
    <h1>Phase 3 — Species Identification</h1>
    <div class="meta">
      <span>Evaluated: YYYY-MM-DD</span>
      <span class="status-badge status-complete">COMPLETE</span>
      <span>Dependencies: Phase 2</span>
    </div>

    <div class="summary-grid">
      <div class="summary-box"><strong>Component</strong>Species Identification</div>
      <div class="summary-box"><strong>Purpose</strong>iNaturalist CV API integration, species storage</div>
      <div class="summary-box"><strong>API</strong>iNaturalist Computer Vision</div>
    </div>

    <h2>Files Created</h2>
    <table>
      <tr><th>File</th><th>Description</th></tr>
      <tr><td><code>src-tauri/src/services/identification.rs</code></td><td>iNaturalist API client</td></tr>
      <tr><td><code>src-tauri/src/services/sync_queue.rs</code></td><td>Offline queue management</td></tr>
      <!-- ... all files ... -->
    </table>

    <h2>API Integration</h2>
    <pre>
<!-- Sample API request/response demonstrating successful identification -->
    </pre>

    <h2>Test Results</h2>
    <pre>
<!-- Paste actual test output here -->
    </pre>

    <h2>Acceptance Criteria</h2>
    <table>
      <tr><th>Criterion</th><th>Status</th><th>Evidence</th></tr>
      <tr>
        <td>Photo sent to iNaturalist returns species matches</td>
        <td class="pass">PASS</td>
        <td>Top 5 matches returned with confidence scores</td>
      </tr>
      <tr>
        <td>User can review and confirm correct species</td>
        <td class="pass">PASS</td>
        <td>Match selection UI works, confirmation stores data</td>
      </tr>
      <tr>
        <td>Species stored with full taxonomy</td>
        <td class="pass">PASS</td>
        <td>Kingdom through genus populated from API response</td>
      </tr>
      <tr>
        <td>Observation linked to confirmed species</td>
        <td class="pass">PASS</td>
        <td><code>species_id</code> updated from NULL to confirmed taxon</td>
      </tr>
      <tr>
        <td>Duplicate species reuses existing record</td>
        <td class="pass">PASS</td>
        <td>Second observation of same species links to existing row</td>
      </tr>
      <tr>
        <td>Offline state handled: queued and user informed</td>
        <td class="pass">PASS</td>
        <td>sync_queue entry created, UI shows "Pending identification"</td>
      </tr>
      <tr>
        <td>Conservation status stored when available</td>
        <td class="pass">PASS</td>
        <td>IUCN status extracted from API response</td>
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
