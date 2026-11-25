use std::path::Path;
use rusqlite::Connection;
use crate::error::AppError;

pub fn open(path: &Path) -> Result<Connection, AppError>{
    
    let conn= Connection::open(path)?;

    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;
        PRAGMA busy_timeout = 5000;",
    )?;
    migrate(&conn)?;
    Ok(conn)
}
#[cfg(test)]
pub fn open_in_memory() -> Result<Connection, AppError> {
    let conn = Connection::open_in_memory()?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<(), AppError> {
    let version: i64 = conn.pragma_query_value(None,
         "user_version",
        |row| row.get(0))?;

    if version < 1{  
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS tasks (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                title       TEXT NOT NULL,
                completed   INTEGER NOT NULL DEFAULT 0,
                created_at  DATETIME NOT NULL DEFAULT (datetime('now', 'localtime')),
                updated_at  DATETIME NOT NULL DEFAULT (datetime('now', 'localtime'))
                );
                CREATE INDEX idx_tasks_completed ON tasks(completed);
                PRAGMA user_version = 1;",
            )?;
    }
    Ok(())
}