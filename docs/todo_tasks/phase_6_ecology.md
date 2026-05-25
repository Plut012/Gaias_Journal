# Phase 6: Living Ecology

**Status:** Not started
**Dependencies:** Phase 5 (journal UI must exist, species detail page must render)
**Parallel with:** None — this is the capstone feature of the MVP

## Goal

Build the living ecology web — the feature that makes Gaia's Journal more than a species checklist. Species connect through real ecological relationships. The user's journal becomes a visual food web that grows richer with every discovery.

## Files to Create

### Frontend
- `src/lib/components/EcologyWeb.svelte` — Interactive graph visualization of species relationships
- `src/lib/components/EcologyNode.svelte` — Single species node in the web (pixel art + name)
- `src/lib/components/EcologyEdge.svelte` — Relationship line between nodes (styled by type)
- `src/lib/components/RelationshipBadge.svelte` — Visual indicator of relationship type
- `src/lib/components/EcologyLegend.svelte` — Legend explaining relationship types and colors
- `src/lib/stores/ecology.ts` — Ecology web state store
- `src/lib/api/ecology.ts` — Typed wrappers for ecology commands
- `src/lib/utils/ecology-layout.ts` — Simple force-directed layout algorithm for the web
- `src/routes/ecology/+page.svelte` — Full ecology web view

### Rust
- `src-tauri/src/services/ecology.rs` — Ecological relationship lookup and inference
- `src-tauri/src/commands/ecology.rs` — Tauri commands for ecology queries
- `src-tauri/src/db/relationship.rs` — Relationship CRUD and graph queries

### Data
- `src-tauri/data/common_relationships.json` — Curated dataset of common ecological relationships (seeded on first launch)

## Interfaces

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyGraph {
    pub nodes: Vec<EcologyNode>,
    pub edges: Vec<EcologyEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyNode {
    pub species: Species,
    pub observation_count: i32,
    pub connected_count: i32,    // number of relationships
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyEdge {
    pub from_species_id: i64,
    pub to_species_id: i64,
    pub relationship_type: String,
    pub source: String,
    pub label: String,           // human-readable: "pollinates", "eats", "hosts"
}

#[tauri::command]
fn get_ecology_web() -> Result<EcologyGraph, String>
// Returns the full ecology graph for all discovered species

#[tauri::command]
fn get_species_relationships(species_id: i64) -> Result<Vec<EcologyEdge>, String>
// Returns relationships for a single species (used on detail page)

#[tauri::command]
fn lookup_relationships(species_id: i64) -> Result<Vec<EcologyEdge>, String>
// Checks common_relationships dataset for known relationships
// involving this species and any other species in the user's journal

#[tauri::command]
fn add_observed_relationship(
    species_a_id: i64,
    species_b_id: i64,
    relationship_type: String,
) -> Result<Relationship, String>
// User manually notes a relationship they observed
```

## Implementation Details

1. **Relationship sources** — Three ways relationships enter the system:
   - **Reference data** — When a new species is confirmed (Phase 3), check `common_relationships.json` for known relationships between this species and any species already in the journal. Auto-add with `source: 'reference'`.
   - **Observed** — User can note relationships they see directly: "I saw this bee on this flower." Mark as `source: 'observed'`.
   - **Inferred** — Future: use shared taxonomy or habitat to suggest possible relationships.

2. **Common relationships dataset** — Curate a JSON dataset of well-known ecological relationships. Focus on broad, common ones first:
   - Pollination: common pollinators ↔ common flowering plants
   - Predation: hawks eat mice, frogs eat insects, etc.
   - Symbiosis: clownfish + anemone, lichen (fungus + algae), etc.
   - Habitat: species associated with specific tree types
   - Keyed by iNaturalist taxon_id OR by family/genus level (so it works broadly)

3. **Ecology web visualization** — Simple force-directed graph rendered with SVG or Canvas:
   - Nodes are species pixel art portraits (small, circular)
   - Edges are curved lines colored by relationship type:
     - Pollination: amber/gold
     - Predation: red
     - Symbiosis: green
     - Parasitism: purple
     - Habitat: brown
     - Food source: orange
   - Nodes with more connections are larger
   - User can tap a node to focus it (shows only its connections)
   - Art nouveau touch: edges have slight organic curves, not straight lines

4. **Layout algorithm** — Implement a simple force-directed layout:
   - Repulsion between all nodes
   - Attraction along edges
   - No external library dependency — keep it under 200 lines
   - Pre-compute layout, don't animate simulation (performance on mobile)

5. **Integration with species detail** — On the species detail page (Phase 5), show a mini ecology section: list of connected species with relationship type badges. Tap any to navigate to that species' detail page.

6. **Empty/sparse states** — With few species, the web is sparse. That's fine — it grows organically. Don't fake density. Show a message: "Discover more species to reveal the web of life around you."

## Test Plan

- [ ] Reference relationships auto-populate when a new species matches existing journal entries
- [ ] Ecology web renders with correct nodes and edges
- [ ] Edge colors match relationship types
- [ ] Tapping a node focuses it and shows only its connections
- [ ] Force-directed layout produces a readable, non-overlapping graph
- [ ] Species detail page shows connected species
- [ ] User can add an observed relationship between two species
- [ ] Relationship deduplication: same pair + type doesn't create duplicates
- [ ] Empty web shows appropriate message
- [ ] Web with 20+ nodes remains performant on mobile
- [ ] Legend correctly explains all relationship types

## Acceptance Criteria

- [ ] Discovering a new species auto-checks for known relationships with existing journal species
- [ ] Ecology web visualizes species and their relationships as an interactive graph
- [ ] Relationship types are visually distinguished by color
- [ ] User can add observed relationships manually
- [ ] Species detail page shows ecological connections
- [ ] Layout is readable and performant with 20+ species
- [ ] The web grows naturally with each new discovery — no artificial connections

## Evaluation Output

Phase deliverable includes `docs/todo_tasks/phase_6_ecology_eval.html` — a standalone HTML document viewable in any browser. As the final MVP phase, this evaluation also includes an overall MVP completeness assessment.

### Evaluation HTML Template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Phase 6 Evaluation — Living Ecology</title>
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
    h3 {
      font-size: 1.05rem;
      color: #5a4a3a;
      margin-top: 1.2rem;
      margin-bottom: 0.4rem;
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
    .mvp-summary {
      background: #ebe7e0;
      border: 2px solid #c4956a;
      border-radius: 6px;
      padding: 1.2rem;
      margin: 1.5rem 0;
    }
    .mvp-summary h3 { color: #3a3530; margin-top: 0; }
    .mvp-phase {
      display: flex;
      justify-content: space-between;
      padding: 0.3rem 0;
      border-bottom: 1px solid #d4c5b3;
    }
    .mvp-phase:last-child { border-bottom: none; }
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
    <h1>Phase 6 — Living Ecology</h1>
    <div class="meta">
      <span>Evaluated: YYYY-MM-DD</span>
      <span class="status-badge status-complete">COMPLETE</span>
      <span>Dependencies: Phase 5</span>
    </div>

    <div class="summary-grid">
      <div class="summary-box"><strong>Component</strong>Living Ecology Web</div>
      <div class="summary-box"><strong>Purpose</strong>Interactive species relationship graph — the core differentiator</div>
      <div class="summary-box"><strong>Visualization</strong>Force-directed SVG graph, no external libs</div>
    </div>

    <h2>Screenshots</h2>
    <div class="screenshot">
      <img src="<!-- ecology web screenshot -->" alt="Ecology web view">
      <div class="caption">Ecology web — species connected by ecological relationships</div>
    </div>
    <div class="screenshot">
      <img src="<!-- focused node screenshot -->" alt="Focused node view">
      <div class="caption">Focused view — tapping a species shows only its connections</div>
    </div>

    <h2>Files Created</h2>
    <table>
      <tr><th>File</th><th>Description</th></tr>
      <tr><td><code>src/lib/components/EcologyWeb.svelte</code></td><td>Interactive graph visualization</td></tr>
      <tr><td><code>src/lib/utils/ecology-layout.ts</code></td><td>Force-directed layout algorithm</td></tr>
      <tr><td><code>src-tauri/src/services/ecology.rs</code></td><td>Relationship lookup and inference</td></tr>
      <tr><td><code>src-tauri/data/common_relationships.json</code></td><td>Curated ecological relationship dataset</td></tr>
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
        <td>New species auto-checks for relationships with existing journal species</td>
        <td class="pass">PASS</td>
        <td>Reference data lookup runs on species confirmation</td>
      </tr>
      <tr>
        <td>Ecology web visualizes species and relationships as interactive graph</td>
        <td class="pass">PASS</td>
        <td>SVG graph with nodes (pixel art) and edges (colored by type)</td>
      </tr>
      <tr>
        <td>Relationship types visually distinguished by color</td>
        <td class="pass">PASS</td>
        <td>Pollination=amber, predation=red, symbiosis=green, etc.</td>
      </tr>
      <tr>
        <td>User can add observed relationships manually</td>
        <td class="pass">PASS</td>
        <td>Select two species + relationship type, stored as 'observed'</td>
      </tr>
      <tr>
        <td>Species detail shows ecological connections</td>
        <td class="pass">PASS</td>
        <td>Related species list with badges on detail page</td>
      </tr>
      <tr>
        <td>Layout readable and performant with 20+ species</td>
        <td class="pass">PASS</td>
        <td>Pre-computed layout, smooth rendering on test device</td>
      </tr>
      <tr>
        <td>Web grows naturally with each discovery</td>
        <td class="pass">PASS</td>
        <td>No artificial connections — all from reference data or user observation</td>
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

    <h2>MVP Completeness Assessment</h2>
    <div class="mvp-summary">
      <h3>Gaia's Journal — MVP Status</h3>
      <div class="mvp-phase">
        <span>Phase 1: Project Scaffold & Core Data</span>
        <span class="pass">COMPLETE</span>
      </div>
      <div class="mvp-phase">
        <span>Phase 2: Camera & Photo Capture</span>
        <span class="pass">COMPLETE</span>
      </div>
      <div class="mvp-phase">
        <span>Phase 3: Species Identification</span>
        <span class="pass">COMPLETE</span>
      </div>
      <div class="mvp-phase">
        <span>Phase 4: Pixel Art Generation</span>
        <span class="pass">COMPLETE</span>
      </div>
      <div class="mvp-phase">
        <span>Phase 5: The Journal</span>
        <span class="pass">COMPLETE</span>
      </div>
      <div class="mvp-phase">
        <span>Phase 6: Living Ecology</span>
        <span class="pass">COMPLETE</span>
      </div>

      <h3 style="margin-top: 1rem;">Core Loop Verified</h3>
      <p>Photograph → Identify → Generate Art → Collect → Connect</p>
      <p>The full MVP loop works end-to-end on a physical device.</p>

      <h3 style="margin-top: 1rem;">Next Steps (Post-MVP)</h3>
      <ul>
        <li>Pixel overworld map (real location → game world)</li>
        <li>Optional sharing / community species map</li>
        <li>Sound identification mode</li>
        <li>Export journal as physical book</li>
      </ul>
    </div>
  </div>
</body>
</html>
```
