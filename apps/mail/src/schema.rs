//! The Mail app's copy. Messages are never deleted (everything is kept): one that left
//! its folder is marked `removed`, and only present ones are shown.

pub const MIGRATIONS: [&str; 3] = [r#"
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
"#, r#"
-- The sign-in step the connector waits for (SPEC 8.6), while there is one: a NeedsUser.
CREATE TABLE sign_in (
    account TEXT PRIMARY KEY,
    prompt TEXT NOT NULL
);
"#, r#"
-- Mail the server took (mail.send answered done), shown as the user's own until the copy
-- in the Sent folder, with the same Message-ID, has synced.
CREATE TABLE sent (
    action TEXT PRIMARY KEY,
    -- The thread it answers; NULL for a new mail or a forward.
    thread INTEGER REFERENCES threads (id),
    message_id TEXT NOT NULL,
    -- The MailDraft as sent.
    draft TEXT NOT NULL,
    -- Unix seconds.
    date INTEGER NOT NULL
);

CREATE INDEX sent_by_thread ON sent (thread, date);
"#];
