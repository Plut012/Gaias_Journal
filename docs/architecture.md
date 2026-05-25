# Architecture

## Tech Stack

| Layer | Technology | Why |
|-------|-----------|-----|
| Framework | **Tauri v2** | Mobile-first, small bundles, native API access, Rust performance |
| Frontend | **SvelteKit + TypeScript** | Minimal boilerplate, compiled reactivity, scoped CSS |
| Backend | **Rust (Tauri commands)** | Native camera/GPS, SQLite, offline queue, file management |
| Database | **SQLite (rusqlite)** | Local-first, offline by default, single-file, no server needed |
| Species ID | **iNaturalist CV API** | Proven model trained on millions of observations, broad taxa coverage |
| Art Generation | **Image generation API** | On-demand pixel art nouveau illustrations for identified species |
| Platform | **Android/iOS** (Tauri mobile) | Where cameras and GPS live |

## Architecture Principles

1. **Local-first** — SQLite is the source of truth. The app works fully offline. Network is a bonus, not a requirement.
2. **Thin frontend** — Svelte components render state. Business logic lives in Rust commands.
3. **Modular services** — Each Rust service (camera, identification, art generation, storage) is independent and replaceable.
4. **Data-driven** — Species, observations, and relationships are pure data. No behavior encoded in data structures.
5. **Queue everything external** — API calls (species ID, art gen) go through an offline-aware queue. Process when online, cache aggressively.

## Data Flow

```
Camera Capture ──→ Photo Storage (local)
                        │
                        ▼
               iNaturalist API ──→ Species Data
                        │              │
                        ▼              ▼
               Art Generation ──→ Pixel Art Cache
                        │
                        ▼
                 SQLite Database
                   │         │
                   ▼         ▼
              Journal UI   Ecology Web
```

## Data Model

### species
```
id              INTEGER PRIMARY KEY     -- iNaturalist taxon_id
common_name     TEXT NOT NULL
scientific_name TEXT NOT NULL
kingdom         TEXT
phylum          TEXT
class           TEXT
order_name      TEXT
family          TEXT
genus           TEXT
conservation    TEXT                    -- IUCN status: LC, NT, VU, EN, CR, EW, EX
pixel_art_path  TEXT                    -- path to cached generated illustration
description     TEXT                    -- brief ecological description
created_at      TIMESTAMP
```

### observation
```
id              INTEGER PRIMARY KEY AUTOINCREMENT
species_id      INTEGER REFERENCES species(id)
photo_path      TEXT NOT NULL           -- local path to original photo
latitude        REAL
longitude       REAL
altitude        REAL
timestamp       TIMESTAMP NOT NULL
season          TEXT                    -- spring, summer, autumn, winter
notes           TEXT                    -- user annotations
weather         TEXT                    -- optional weather data
pending_sync    BOOLEAN DEFAULT FALSE   -- queued for sharing
```

### relationship
```
id                INTEGER PRIMARY KEY AUTOINCREMENT
species_a_id      INTEGER REFERENCES species(id)
species_b_id      INTEGER REFERENCES species(id)
relationship_type TEXT NOT NULL         -- pollination, predation, symbiosis, parasitism, habitat, food_source
source            TEXT DEFAULT 'reference'  -- 'observed', 'reference', 'inferred'
created_at        TIMESTAMP
```

### sync_queue
```
id              INTEGER PRIMARY KEY AUTOINCREMENT
action          TEXT NOT NULL           -- 'identify', 'generate_art', 'share'
payload         TEXT NOT NULL           -- JSON payload
status          TEXT DEFAULT 'pending'  -- pending, processing, complete, failed
retries         INTEGER DEFAULT 0
created_at      TIMESTAMP
```

## Directory Structure

```
Gaias_Journal/
├── docs/
│   ├── overview.md
│   ├── architecture.md
│   └── todo_tasks/
│       ├── phase_1_scaffold.md
│       ├── phase_2_camera.md
│       ├── phase_3_identification.md
│       ├── phase_4_pixel_art.md
│       ├── phase_5_journal_ui.md
│       └── phase_6_ecology.md
├── src/                          # SvelteKit frontend
│   ├── lib/
│   │   ├── components/           # Svelte UI components
│   │   ├── stores/               # Svelte stores (reactive state)
│   │   ├── types/                # TypeScript type definitions
│   │   ├── utils/                # Helper functions
│   │   └── api/                  # Tauri command wrappers
│   └── routes/                   # SvelteKit pages
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── commands/             # Tauri IPC commands
│   │   ├── db/                   # Database operations
│   │   └── services/             # Business logic (camera, ID, art gen)
│   └── migrations/               # SQLite migrations
├── assets/
│   ├── sprites/                  # Cached pixel art (generated)
│   └── ui/                       # UI art assets (borders, frames, icons)
├── CLAUDE.md
├── README.md
└── title.art
```

## Tauri Commands (Rust → JS Bridge)

```rust
// Camera & Location
#[tauri::command] fn capture_photo() -> Result<PhotoData>
#[tauri::command] fn get_location() -> Result<GeoLocation>

// Species Identification
#[tauri::command] fn identify_species(photo_path: String) -> Result<SpeciesMatch>
#[tauri::command] fn confirm_species(observation_id: i64, species_id: i64) -> Result<()>

// Art Generation
#[tauri::command] fn generate_pixel_art(species: SpeciesInfo) -> Result<String>  // returns art path

// Journal
#[tauri::command] fn get_journal() -> Result<Vec<JournalEntry>>
#[tauri::command] fn get_species_detail(id: i64) -> Result<SpeciesDetail>
#[tauri::command] fn get_ecology_web() -> Result<EcologyGraph>
#[tauri::command] fn add_observation_notes(id: i64, notes: String) -> Result<()>

// Sync
#[tauri::command] fn process_sync_queue() -> Result<SyncStatus>
```

## Offline Strategy

1. **Photo capture** — always works, stored locally
2. **Species ID** — queued if offline, processed on reconnect. Show "pending identification" state
3. **Art generation** — queued if offline. Show species name with placeholder frame until art arrives
4. **Journal browsing** — always works, fully local
5. **Sharing** — queued, synced when online

## Future Considerations (Not MVP)

- Pixel overworld map (real location → game world)
- Community species map (shared discoveries)
- Sound identification mode (bird calls, frog calls)
- AR overlay mode
- Export journal as physical book
