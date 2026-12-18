//! The app's SQLite copy: one writer connection, and a read connection per reader.

use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::Error;

pub const DATABASE_FILE: &str = "app.sqlite";

/// Opens the writer connection and brings the schema up to date. `migrations[0]` takes
/// the schema from version 0 to 1, and so on; a schema newer than the list is refused.
pub fn open_writer(path: &Path, migrations: &[&str]) -> Result<Connection, Error> {
    let mut connection = Connection::open(path)?;
    let journal_mode: String =
        connection.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(Error::Invalid(format!("journal mode stayed {journal_mode}")));
    }
    connection.pragma_update(None, "synchronous", "FULL")?;
    connection.pragma_update(None, "foreign_keys", true)?;
    migrate(&mut connection, migrations)?;
    Ok(connection)
}

/// A connection for reading only, beside the writer (WAL allows both).
pub fn open_reader(path: &Path) -> Result<Connection, Error> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.pragma_update(None, "foreign_keys", true)?;
    Ok(connection)
}

fn migrate(connection: &mut Connection, migrations: &[&str]) -> Result<(), Error> {
    let known = migrations.len() as i64;
    let found: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if found > known {
        return Err(Error::NewerSchema { found, known });
    }
    if found == known {
        return Ok(());
    }
    let transaction = connection.transaction()?;
    for migration in &migrations[found as usize..] {
        transaction.execute_batch(migration)?;
    }
    transaction.pragma_update(None, "user_version", known)?;
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TempDataDir;

    const MIGRATIONS: [&str; 2] = [
        "CREATE TABLE notes (id INTEGER PRIMARY KEY);",
        "ALTER TABLE notes ADD COLUMN text TEXT NOT NULL DEFAULT '';",
    ];

    fn schema_version(connection: &Connection) -> i64 {
        connection.pragma_query_value(None, "user_version", |row| row.get(0)).unwrap()
    }

    #[test]
    fn applies_only_the_migrations_above_the_stored_version() {
        let data = TempDataDir::new();
        let path = data.path().join(DATABASE_FILE);
        open_writer(&path, &MIGRATIONS[..1]).unwrap();

        let connection = open_writer(&path, &MIGRATIONS).unwrap();

        assert_eq!(schema_version(&connection), 2);
        connection.execute("INSERT INTO notes (text) VALUES ('kept')", []).unwrap();
    }

    #[test]
    fn runs_in_wal_mode_with_full_sync() {
        let data = TempDataDir::new();
        let connection = open_writer(&data.path().join(DATABASE_FILE), &MIGRATIONS).unwrap();

        let journal: String =
            connection.pragma_query_value(None, "journal_mode", |row| row.get(0)).unwrap();
        let synchronous: i64 =
            connection.pragma_query_value(None, "synchronous", |row| row.get(0)).unwrap();
        assert_eq!(journal, "wal");
        assert_eq!(synchronous, 2);
    }

    #[test]
    fn refuses_a_newer_schema_and_leaves_it_alone() {
        let data = TempDataDir::new();
        let path = data.path().join(DATABASE_FILE);
        open_writer(&path, &MIGRATIONS).unwrap();

        let refused = open_writer(&path, &MIGRATIONS[..1]);

        assert!(matches!(refused, Err(Error::NewerSchema { found: 2, known: 1 })));
        assert_eq!(schema_version(&Connection::open(&path).unwrap()), 2);
    }

    #[test]
    fn a_failing_migration_changes_nothing() {
        let data = TempDataDir::new();
        let path = data.path().join(DATABASE_FILE);

        let failed = open_writer(&path, &[MIGRATIONS[0], "NOT SQL"]);

        assert!(matches!(failed, Err(Error::Database(_))));
        let connection = Connection::open(&path).unwrap();
        assert_eq!(schema_version(&connection), 0);
        let tables: i64 = connection
            .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'notes'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(tables, 0);
    }
}
