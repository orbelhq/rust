use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};

/// Opens the database of `url`, such as `sqlite:storage/database.sqlite`, and applies its new migrations.
///
/// The file is created when it is missing. `sqlite::memory:` is an empty database, for a test.
pub(crate) async fn open(url: &str) -> sqlx::Result<SqlitePool> {
    let options = url.parse::<SqliteConnectOptions>()?.create_if_missing(true).journal_mode(SqliteJournalMode::Wal);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;

    Ok(pool)
}
