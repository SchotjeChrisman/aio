//! The Mail app's copy. Messages are never deleted (everything is kept): one that left
//! its folder is marked `removed`, and only present ones are shown.

pub const MIGRATIONS: [&str; 1] = [r#"
CREATE TABLE threads (
    id INTEGER PRIMARY KEY,
    -- The first Message-ID of the References chain, else In-Reply-To, else the own one.
    root TEXT NOT NULL UNIQUE
);

CREATE TABLE messages (
    id INTEGER PRIMARY KEY,
    -- The connector's id, unique among the present messages of a folder only: a reset
    -- folder hands out the old ids again.
    remote_id TEXT NOT NULL,
    folder TEXT NOT NULL,
    thread INTEGER NOT NULL REFERENCES threads (id),
    -- Unix seconds, from the header's date.
    date INTEGER NOT NULL,
    seen INTEGER NOT NULL,
    removed INTEGER NOT NULL DEFAULT 0,
    -- The MailHeader as the connector last sent it.
    header TEXT NOT NULL,
    text TEXT NOT NULL,
    html TEXT
);

CREATE UNIQUE INDEX messages_present ON messages (folder, remote_id) WHERE removed = 0;
CREATE INDEX messages_by_thread ON messages (thread, date);

CREATE TABLE cursors (
    folder TEXT PRIMARY KEY,
    cursor TEXT NOT NULL
);
"#];
