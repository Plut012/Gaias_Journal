//! Offline queue management for deferred API calls.

use crate::db::schema::SyncQueueItem;
use crate::db::DbError;
use rusqlite::Connection;

/// Add an action to the sync queue for later processing.
pub fn enqueue(conn: &Connection, action: &str, payload: &str) -> Result<i64, DbError> {
    conn.execute(
        "INSERT INTO sync_queue (action, payload) VALUES (?1, ?2)",
        rusqlite::params![action, payload],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Fetch all pending (not yet completed) items from the sync queue.
pub fn get_pending(conn: &Connection) -> Result<Vec<SyncQueueItem>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, action, payload, status, retries, created_at
         FROM sync_queue WHERE status = 'pending' ORDER BY created_at ASC",
    )?;
    let items = stmt
        .query_map([], |row| {
            Ok(SyncQueueItem {
                id: row.get(0)?,
                action: row.get(1)?,
                payload: row.get(2)?,
                status: row.get(3)?,
                retries: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(items)
}

/// Mark a queued item as successfully completed.
pub fn mark_complete(conn: &Connection, id: i64) -> Result<(), DbError> {
    conn.execute(
        "UPDATE sync_queue SET status = 'complete' WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

/// Mark a queued item as failed and increment its retry counter.
pub fn mark_failed(conn: &Connection, id: i64) -> Result<(), DbError> {
    conn.execute(
        "UPDATE sync_queue SET status = 'failed', retries = retries + 1 WHERE id = ?1",
        [id],
    )?;
    Ok(())
}
