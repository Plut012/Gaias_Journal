# Phase 1: Project Scaffold & Core Data

**Status:** Complete
**Dependencies:** None
**Parallel with:** None — this is the foundation

## Goal

Set up the Tauri v2 mobile project with SvelteKit frontend, SQLite database, and core data types. Everything builds and runs on a device.

## Files to Create

### Tauri / Rust
- `src-tauri/Cargo.toml` — Rust dependencies (tauri, rusqlite, serde, serde_json, chrono, reqwest, tokio)
- `src-tauri/tauri.conf.json` — Tauri v2 mobile configuration, permissions (camera, geolocation, filesystem)
- `src-tauri/src/main.rs` — Tauri app entry point, register all commands
- `src-tauri/src/db/mod.rs` — Database module (init, connection pool)
- `src-tauri/src/db/schema.rs` — SQLite schema creation (species, observation, relationship, sync_queue tables)
- `src-tauri/migrations/001_initial.sql` — Initial migration SQL

### Frontend
- `package.json` — Node dependencies (SvelteKit, TypeScript, @tauri-apps/api)
- `svelte.config.js` — SvelteKit config (static adapter for Tauri)
- `tsconfig.json` — Strict TypeScript config
- `vite.config.ts` — Vite config with Tauri integration
- `src/lib/types/species.ts` — Species type definitions (mirrors Rust structs)
- `src/lib/types/observation.ts` — Observation type definitions
- `src/lib/types/ecology.ts` — Relationship and ecology web types
- `src/lib/api/tauri.ts` — Typed wrappers around Tauri invoke() calls
- `src/routes/+layout.svelte` — Root layout (art nouveau frame, navigation)
- `src/routes/+page.svelte` — Home/landing page

## Interfaces

### Rust Types
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Species {
    pub id: i64,                    // iNaturalist taxon_id
    pub common_name: String,
    pub scientific_name: String,
    pub kingdom: Option<String>,
    pub phylum: Option<String>,
    pub class: Option<String>,
    pub order_name: Option<String>,
    pub family: Option<String>,
    pub genus: Option<String>,
    pub conservation: Option<String>,
    pub pixel_art_path: Option<String>,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: i64,
    pub species_id: i64,
    pub photo_path: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub altitude: Option<f64>,
    pub timestamp: String,
    pub season: Option<String>,
    pub notes: Option<String>,
    pub weather: Option<String>,
    pub pending_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: i64,
    pub species_a_id: i64,
    pub species_b_id: i64,
    pub relationship_type: String,  // pollination, predation, symbiosis, parasitism, habitat, food_source
    pub source: String,             // observed, reference, inferred
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncQueueItem {
    pub id: i64,
    pub action: String,
    pub payload: String,
    pub status: String,
    pub retries: i32,
    pub created_at: String,
}
```

### TypeScript Types
```typescript
interface Species {
  id: number;
  common_name: string;
  scientific_name: string;
  kingdom?: string;
  phylum?: string;
  class?: string;
  order_name?: string;
  family?: string;
  genus?: string;
  conservation?: string;
  pixel_art_path?: string;
  description?: string;
  created_at: string;
}

interface Observation {
  id: number;
  species_id: number;
  photo_path: string;
  latitude?: number;
  longitude?: number;
  altitude?: number;
  timestamp: string;
  season?: string;
  notes?: string;
  weather?: string;
  pending_sync: boolean;
}

interface Relationship {
  id: number;
  species_a_id: number;
  species_b_id: number;
  relationship_type: RelationshipType;
  source: 'observed' | 'reference' | 'inferred';
  created_at: string;
}

type RelationshipType = 'pollination' | 'predation' | 'symbiosis' | 'parasitism' | 'habitat' | 'food_source';
type ConservationStatus = 'LC' | 'NT' | 'VU' | 'EN' | 'CR' | 'EW' | 'EX';
type Season = 'spring' | 'summer' | 'autumn' | 'winter';
```

### Database Commands
```rust
#[tauri::command]
fn init_database(app: tauri::AppHandle) -> Result<(), String>

#[tauri::command]
fn get_stats() -> Result<JournalStats, String>
// Returns: { species_count, observation_count, relationship_count }
```

## Implementation Details

1. **Tauri v2 mobile setup** — Use `cargo tauri init` with mobile targets enabled. Configure permissions for camera, geolocation, and filesystem access in `tauri.conf.json`.

2. **SQLite initialization** — On app launch, check for database file in app data directory. Run migrations if needed. Use rusqlite with WAL mode for concurrent reads.

3. **Migration system** — Simple: embed SQL files, track applied migrations in a `_migrations` table. No ORM — raw SQL for clarity.

4. **Type synchronization** — Rust structs and TypeScript interfaces must match exactly. Any schema change updates both.

5. **SvelteKit adapter** — Use `@sveltejs/adapter-static` since Tauri serves static files. Disable SSR.

## Test Plan

- [ ] Tauri project builds for desktop target
- [ ] Tauri project builds for Android target
- [ ] SQLite database initializes on first launch
- [ ] Migration system creates all four tables (species, observation, relationship, sync_queue)
- [ ] Rust types serialize/deserialize correctly to JSON
- [ ] TypeScript types match Rust types (manual verification)
- [ ] `get_stats()` returns zeroes on fresh database
- [ ] SvelteKit dev server starts and root layout renders
- [ ] App launches on Android emulator with blank home screen

## Acceptance Criteria

- [ ] `cargo tauri dev` launches the app with SvelteKit frontend rendering inside Tauri
- [ ] SQLite database file is created in app data directory on first launch
- [ ] All four tables exist with correct schemas
- [ ] Rust-to-JS bridge works: calling `get_stats()` from Svelte returns valid JSON
- [ ] Project compiles with zero warnings in both Rust and TypeScript strict mode

## Evaluation Output

Phase deliverable includes `docs/todo_tasks/phase_1_scaffold_eval.html` — a standalone HTML document viewable in any browser.

### Evaluation HTML Template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Phase 1 Evaluation — Project Scaffold & Core Data</title>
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
    <h1>Phase 1 — Project Scaffold & Core Data</h1>
    <div class="meta">
      <span>Evaluated: YYYY-MM-DD</span>
      <span class="status-badge status-complete">COMPLETE</span>
      <span>Dependencies: None</span>
    </div>

    <div class="summary-grid">
      <div class="summary-box"><strong>Component</strong>Project Scaffold & Core Data</div>
      <div class="summary-box"><strong>Purpose</strong>Tauri v2 + SvelteKit + SQLite foundation</div>
      <div class="summary-box"><strong>Stack</strong>Rust, TypeScript, SQLite</div>
    </div>

    <h2>Files Created</h2>
    <table>
      <tr><th>File</th><th>Description</th></tr>
      <!-- One row per file created in this phase -->
      <tr><td><code>src-tauri/Cargo.toml</code></td><td>Rust dependencies</td></tr>
      <tr><td><code>src-tauri/tauri.conf.json</code></td><td>Tauri v2 mobile config and permissions</td></tr>
      <!-- ... all files ... -->
    </table>

    <h2>Test Results</h2>
    <pre>
<!-- Paste actual test/build output here -->
    </pre>

    <h2>Acceptance Criteria</h2>
    <table>
      <tr><th>Criterion</th><th>Status</th><th>Evidence</th></tr>
      <tr>
        <td><code>cargo tauri dev</code> launches app with SvelteKit frontend</td>
        <td class="pass">PASS</td>
        <td>App window opens, root layout renders</td>
      </tr>
      <tr>
        <td>SQLite database created in app data directory</td>
        <td class="pass">PASS</td>
        <td>File exists at expected path after first launch</td>
      </tr>
      <tr>
        <td>All four tables exist with correct schemas</td>
        <td class="pass">PASS</td>
        <td>Migration creates species, observation, relationship, sync_queue</td>
      </tr>
      <tr>
        <td>Rust-to-JS bridge: <code>get_stats()</code> returns valid JSON</td>
        <td class="pass">PASS</td>
        <td>Returns <code>{ species_count: 0, observation_count: 0, relationship_count: 0 }</code></td>
      </tr>
      <tr>
        <td>Zero warnings in Rust and TypeScript strict mode</td>
        <td class="pass">PASS</td>
        <td>Clean build output</td>
      </tr>
    </table>

    <h2>Implementation Notes</h2>
    <ul>
      <li><!-- Key decisions, deviations from plan, rationale --></li>
    </ul>

    <h2>Deviations</h2>
    <ul>
      <li><!-- Any changes from the phase plan and why --></li>
    </ul>
  </div>
</body>
</html>
```
