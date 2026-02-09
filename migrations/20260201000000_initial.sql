-- Create events table
CREATE TABLE IF NOT EXISTS events (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content_type TEXT NOT NULL,
    commence_time TIMESTAMP NOT NULL,
    source TEXT NOT NULL,
    url TEXT,
    thumbnail TEXT,
    home_team TEXT,
    away_team TEXT,
    venue TEXT,
    category_id TEXT,
    category_name TEXT,
    metadata TEXT, -- JSON
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Create streams table
CREATE TABLE IF NOT EXISTS streams (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id TEXT NOT NULL,
    streamer TEXT NOT NULL,
    link_name TEXT NOT NULL,
    url TEXT NOT NULL,
    quality TEXT NOT NULL,
    language TEXT NOT NULL,
    ads INTEGER DEFAULT 0,
    mobile_supported BOOLEAN DEFAULT 1,
    note TEXT,
    referer TEXT,
    headers TEXT, -- JSON
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (event_id) REFERENCES events(id) ON DELETE CASCADE
);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_events_content_type ON events(content_type);
CREATE INDEX IF NOT EXISTS idx_events_commence_time ON events(commence_time);
CREATE INDEX IF NOT EXISTS idx_events_source ON events(source);
CREATE INDEX IF NOT EXISTS idx_streams_event_id ON streams(event_id);
