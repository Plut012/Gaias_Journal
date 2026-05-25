# Gaia's Journal

A mobile nature journal where you photograph real plants and animals, identify them, and build a personal ecology rendered in pixel art nouveau style.

Pokemon Go + eBird — for all of nature.

## Features

- **Photo identification** — Snap a photo; iNaturalist CV identifies the species
- **Pixel art journal** — Each species gets a generated pixel art nouveau illustration
- **Living ecology** — Species connect through real ecological relationships (pollination, predation, symbiosis)
- **Seasonal depth** — Track how species change across seasons
- **Conservation awareness** — Real IUCN rarity, not artificial tiers
- **Offline-first** — Works without signal; syncs when you're back

## Tech Stack

- Tauri v2 (mobile-first)
- SvelteKit + TypeScript
- Rust backend
- SQLite (local-first)
- iNaturalist CV API
- AI pixel art generation

## Setup

```bash
# Prerequisites: Rust, Node.js, Android SDK / Xcode

# Install dependencies
npm install

# Run development (desktop)
cargo tauri dev

# Run development (mobile)
cargo tauri android dev
cargo tauri ios dev
```

## Project Structure

```
src/            # SvelteKit frontend
src-tauri/      # Rust backend (Tauri commands, database, services)
assets/         # Pixel art sprites and UI assets
docs/           # Architecture and planning docs
```

## Philosophy

Simple, robust, clever — in that order. The app encourages you to look up from the screen, not stare at it. No quests, no streaks, no social pressure. Just you and the world outside.

## License

TBD
