# Phase 5: The Journal

**Status:** Not started
**Dependencies:** Phase 3 (species data must exist), Phase 4 (pixel art must render)
**Parallel with:** Can begin frontend work once Phase 3 API is working; pixel art integration after Phase 4

## Goal

Build the journal UI — the heart of the app. A beautiful, browseable collection of discovered species with their pixel art portraits, observation details, seasonal data, and conservation status. This is the "Pokedex" — the thing you open to admire what you've found.

## Files to Create

### Frontend
- `src/lib/components/JournalGrid.svelte` — Grid of discovered species as pixel art cards
- `src/lib/components/JournalEntry.svelte` — Single species card in the grid (art + name + count)
- `src/lib/components/SpeciesDetail.svelte` — Full species detail page (art, taxonomy, observations, ecology)
- `src/lib/components/ObservationList.svelte` — List of observations for a species (photos, dates, locations)
- `src/lib/components/SeasonalRing.svelte` — Visual indicator of which seasons a species has been observed in
- `src/lib/components/ConservationBadge.svelte` — IUCN status badge with color coding
- `src/lib/components/TaxonomyBreadcrumb.svelte` — Kingdom > Phylum > Class > Order > Family > Genus
- `src/lib/components/JournalStats.svelte` — Summary stats: species count, observations, taxa breakdown
- `src/lib/stores/journal.ts` — Journal state store (species list, filters, sort)
- `src/lib/api/journal.ts` — Typed wrappers for journal commands
- `src/lib/utils/taxonomy.ts` — Taxonomy helpers (grouping, display names)
- `src/routes/journal/+page.svelte` — Journal grid page
- `src/routes/journal/[id]/+page.svelte` — Species detail page

### Rust
- `src-tauri/src/commands/journal.rs` — Tauri commands for journal queries

### Assets
- `assets/ui/journal_bg.png` — Journal page background texture (parchment, subtle)

## Interfaces

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub species: Species,
    pub observation_count: i32,
    pub first_seen: String,
    pub last_seen: String,
    pub seasons_observed: Vec<String>,   // which seasons this species has been seen in
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesDetail {
    pub species: Species,
    pub observations: Vec<Observation>,
    pub relationships: Vec<RelationshipDisplay>,
    pub seasons_observed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipDisplay {
    pub related_species: Species,
    pub relationship_type: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalStats {
    pub species_count: i32,
    pub observation_count: i32,
    pub kingdom_breakdown: HashMap<String, i32>,  // "Animalia": 12, "Plantae": 8
    pub conservation_counts: HashMap<String, i32>, // "LC": 15, "VU": 2
}

#[tauri::command]
fn get_journal(sort_by: Option<String>, filter_kingdom: Option<String>) -> Result<Vec<JournalEntry>, String>

#[tauri::command]
fn get_species_detail(species_id: i64) -> Result<SpeciesDetail, String>

#[tauri::command]
fn get_journal_stats() -> Result<JournalStats, String>

#[tauri::command]
fn add_observation_notes(observation_id: i64, notes: String) -> Result<(), String>
```

## Implementation Details

1. **Journal grid** — Species displayed as pixel art cards in a responsive grid. Each card shows: pixel art portrait (in frame), common name, observation count, seasonal ring. Sorted by most recently observed by default.

2. **Filtering & sorting** — Filter by kingdom (Animals, Plants, Fungi). Sort by: recent, alphabetical, observation count, rarity. Keep it simple — dropdown, not a complex filter panel.

3. **Species detail page** — Full-screen species page:
   - Large pixel art portrait with conservation-appropriate frame
   - Common name + scientific name (italic)
   - Taxonomy breadcrumb
   - Conservation status badge
   - Seasonal ring showing which seasons observed
   - Observation timeline (photos + dates + locations)
   - Ecology connections (related species, visible but detailed in Phase 6)
   - User notes

4. **Seasonal ring** — A simple four-segment ring (spring/summer/autumn/winter). Segments fill with color when the species has been observed in that season. Subtle art nouveau styling — vine-like borders.

5. **Conservation badge** — Color coded: LC=green, NT=olive, VU=amber, EN=orange, CR=red, EW/EX=gray. Small badge, not dominant — information, not gamification.

6. **Art nouveau UI styling** — The journal should feel like opening a beautiful book. Parchment-toned backgrounds, organic vine borders between sections, flowing decorative dividers. Pixel-rendered but clearly art nouveau-inspired.

7. **Empty state** — When journal is empty, show an inviting message: "Your journal is empty. Step outside and discover something." with a subtle illustration.

## Test Plan

- [ ] Journal grid renders species cards with pixel art
- [ ] Cards show correct observation count and name
- [ ] Filtering by kingdom works correctly
- [ ] Sorting by recent/alphabetical/count works correctly
- [ ] Species detail page shows all expected sections
- [ ] Seasonal ring correctly reflects observation seasons
- [ ] Conservation badge shows correct color for each status
- [ ] Taxonomy breadcrumb displays full hierarchy
- [ ] Observation list shows all observations for a species
- [ ] User can add/edit notes on an observation
- [ ] Empty state displays when no species discovered
- [ ] Navigation between grid and detail is smooth
- [ ] Journal stats show accurate counts

## Acceptance Criteria

- [ ] Journal grid displays all discovered species with pixel art portraits
- [ ] Species detail page shows complete information (taxonomy, conservation, seasons, observations)
- [ ] Filtering and sorting work correctly
- [ ] Seasonal ring visually indicates observation seasons
- [ ] Conservation status is displayed with appropriate visual treatment
- [ ] User can navigate fluidly between grid and detail views
- [ ] Art nouveau styling is consistent and cohesive
- [ ] Empty state is inviting, not discouraging

## Evaluation Output

Phase deliverable includes `docs/todo_tasks/phase_5_journal_ui_eval.html` — a standalone HTML document viewable in any browser.

### Evaluation HTML Template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Phase 5 Evaluation — The Journal</title>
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
    .screenshot {
      margin: 1rem 0;
      text-align: center;
    }
    .screenshot img {
      max-width: 100%;
      border: 1px solid #d4c5b3;
      border-radius: 4px;
    }
    .screenshot .caption {
      font-size: 0.85rem;
      color: #7a6a5a;
      margin-top: 0.3rem;
    }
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
    <h1>Phase 5 — The Journal</h1>
    <div class="meta">
      <span>Evaluated: YYYY-MM-DD</span>
      <span class="status-badge status-complete">COMPLETE</span>
      <span>Dependencies: Phase 3, Phase 4</span>
    </div>

    <div class="summary-grid">
      <div class="summary-box"><strong>Component</strong>Journal UI</div>
      <div class="summary-box"><strong>Purpose</strong>Browseable species collection with pixel art portraits</div>
      <div class="summary-box"><strong>Pages</strong>Journal grid, species detail</div>
    </div>

    <h2>Screenshots</h2>
    <div class="screenshot">
      <img src="<!-- journal grid screenshot -->" alt="Journal grid view">
      <div class="caption">Journal grid — discovered species with pixel art cards</div>
    </div>
    <div class="screenshot">
      <img src="<!-- species detail screenshot -->" alt="Species detail view">
      <div class="caption">Species detail — taxonomy, seasonal ring, observations, ecology</div>
    </div>

    <h2>Files Created</h2>
    <table>
      <tr><th>File</th><th>Description</th></tr>
      <tr><td><code>src/lib/components/JournalGrid.svelte</code></td><td>Grid of discovered species cards</td></tr>
      <tr><td><code>src/lib/components/SpeciesDetail.svelte</code></td><td>Full species detail page</td></tr>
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
        <td>Journal grid displays all discovered species with pixel art</td>
        <td class="pass">PASS</td>
        <td>Grid renders species cards with cached art, names, observation counts</td>
      </tr>
      <tr>
        <td>Species detail shows complete info</td>
        <td class="pass">PASS</td>
        <td>Taxonomy, conservation, seasons, observations all present</td>
      </tr>
      <tr>
        <td>Filtering and sorting work</td>
        <td class="pass">PASS</td>
        <td>Filter by kingdom, sort by recent/alpha/count/rarity</td>
      </tr>
      <tr>
        <td>Seasonal ring indicates observation seasons</td>
        <td class="pass">PASS</td>
        <td>Four-segment ring fills for observed seasons</td>
      </tr>
      <tr>
        <td>Conservation status displayed with visual treatment</td>
        <td class="pass">PASS</td>
        <td>Color-coded badge: LC=green through CR=red</td>
      </tr>
      <tr>
        <td>Fluid navigation between grid and detail</td>
        <td class="pass">PASS</td>
        <td>Tap card → detail, back button → grid, no jank</td>
      </tr>
      <tr>
        <td>Art nouveau styling is consistent and cohesive</td>
        <td class="pass">PASS</td>
        <td>See screenshots — parchment tones, vine borders, organic frames</td>
      </tr>
      <tr>
        <td>Empty state is inviting</td>
        <td class="pass">PASS</td>
        <td>"Your journal is empty" message with subtle illustration</td>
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
