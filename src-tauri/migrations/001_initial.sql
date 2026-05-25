CREATE TABLE IF NOT EXISTS species (
    id              INTEGER PRIMARY KEY,
    common_name     TEXT NOT NULL,
    scientific_name TEXT NOT NULL,
    kingdom         TEXT,
    phylum          TEXT,
    class           TEXT,
    order_name      TEXT,
    family          TEXT,
    genus           TEXT,
    conservation    TEXT,
    pixel_art_path  TEXT,
    description     TEXT,
    created_at      TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS observation (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    species_id   INTEGER REFERENCES species(id),
    photo_path   TEXT NOT NULL,
    latitude     REAL,
    longitude    REAL,
    altitude     REAL,
    timestamp    TIMESTAMP NOT NULL,
    season       TEXT,
    notes        TEXT,
    weather      TEXT,
    pending_sync BOOLEAN DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS relationship (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    species_a_id      INTEGER NOT NULL REFERENCES species(id),
    species_b_id      INTEGER NOT NULL REFERENCES species(id),
    relationship_type TEXT NOT NULL,
    source            TEXT DEFAULT 'reference',
    created_at        TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS sync_queue (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    action     TEXT NOT NULL,
    payload    TEXT NOT NULL,
    status     TEXT DEFAULT 'pending',
    retries    INTEGER DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
