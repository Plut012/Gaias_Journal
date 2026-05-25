# CLAUDE.md — Gaia's Journal

## Project Overview

Mobile-first nature journal app. Photograph real plants/animals, identify them via iNaturalist API, generate pixel art nouveau illustrations, and build a personal ecology web. Tauri v2 + SvelteKit + Rust + SQLite.

## Core Philosophy

Simple, robust, clever — in that order. The app encourages looking up from the screen, not staring at it.

## Tech Stack

- **Tauri v2** — mobile-first framework (Android/iOS)
- **SvelteKit + TypeScript (strict)** — frontend
- **Rust** — backend commands, database, services
- **SQLite (rusqlite)** — local-first database
- **iNaturalist CV API** — species identification
- **Image generation API** — pixel art nouveau illustrations

## Architecture Rules

- Local-first: SQLite is the source of truth. App works fully offline.
- Thin frontend: Svelte renders state. Logic lives in Rust.
- All external API calls go through the offline-aware sync queue.
- Species and observations are pure data (structs/types, not classes with behavior).
- One component per file. Scoped CSS. TypeScript strict mode.

## What NOT to Build

- No quest/task/challenge systems — this is free-form exploration
- No social feeds, likes, followers, or gamification pressure
- No daily streaks or FOMO mechanics
- No login walls — journal works immediately, account optional for sharing
- No artificial rarity — all rarity comes from real conservation data
- No analytics tracking beyond what's needed for the app to function

## Code Style

### Rust
- Use `Result<T, Error>` everywhere, no unwrap in production code
- Descriptive error types per module
- Database operations in `src-tauri/src/db/`
- Business logic in `src-tauri/src/services/`
- Tauri commands in `src-tauri/src/commands/` — thin wrappers over services

### TypeScript/Svelte
- Strict mode always
- Types mirror Rust structs in `src/lib/types/`
- Stores for reactive state in `src/lib/stores/`
- Tauri command wrappers in `src/lib/api/`
- Props over context, scoped CSS per component

### General
- Flat structure unless depth is justified
- Functions over classes when no state is needed
- Logging module, not console.log
- Clear error messages the user can act on

## Development Commands

```bash
# Frontend dev
npm run dev

# Tauri dev (mobile)
cargo tauri android dev
cargo tauri ios dev

# Tauri dev (desktop, for testing)
cargo tauri dev

# Build
cargo tauri android build
cargo tauri ios build
```

## Key Docs

- `docs/overview.md` — vision, philosophy, inspirations
- `docs/architecture.md` — tech stack, data model, data flow
- `docs/todo_tasks/` — phase implementation plans
