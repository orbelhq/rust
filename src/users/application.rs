use orbel::{Page, Paging};
use schemars::JsonSchema;
use serde::Deserialize;
use sqlx::SqlitePool;
use sqlx::error::DatabaseError;

/// A user as it is stored. The API shows it as a `UserResponse`, its public contract.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct User {
    pub(crate) id: i64,
    pub(crate) email: String,
    pub(crate) name: String,
}

/// The query of a list: `?name=Ada&sort=-id`.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct ListUsers {
    name: Option<String>,
    sort: Option<Sort>,
}

/// The order of a list: by id unless the client asks for another.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Sort {
    Id,
    #[serde(rename = "-id")]
    NewestFirst,
    Name,
}

/// What it takes to create a user.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateUser {
    #[schemars(email, length(max = 254))]
    email: String,
    #[schemars(length(min = 1, max = 80))]
    name: String,
}

/// The changes of a user: only the fields sent change.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct UpdateUser {
    #[schemars(email, length(max = 254))]
    email: Option<String>,
    #[schemars(length(min = 1, max = 80))]
    name: Option<String>,
}

/// Why a use case fails.
#[derive(Debug)]
pub(crate) enum UserError {
    Missing(i64),
    EmailTaken,
    Database(sqlx::Error),
}

/// The use cases of the users. Its clones share the same pool of connections.
#[derive(Debug, Clone)]
pub(crate) struct Users(SqlitePool);

impl Users {
    pub(crate) const fn new(pool: SqlitePool) -> Self {
        Self(pool)
    }

    /// A page of the users of that name, if any, in the order of the query.
    pub(crate) async fn list(&self, query: &ListUsers, paging: Paging) -> Result<Page<User>, UserError> {
        let count = "SELECT COUNT(*) FROM users WHERE ?1 IS NULL OR name = ?1";
        let total = sqlx::query_scalar(count).bind(&query.name).fetch_one(&self.0).await?;
        let found = sqlx::query_as(query.sort.unwrap_or(Sort::Id).statement())
            .bind(&query.name)
            .bind(paging.limit())
            .bind(paging.offset())
            .fetch_all(&self.0)
            .await?;

        Ok(Page::new(found, paging.meta(total)))
    }

    pub(crate) async fn find(&self, id: i64) -> Result<User, UserError> {
        let found = sqlx::query_as("SELECT id, email, name FROM users WHERE id = ?1").bind(id);

        found.fetch_optional(&self.0).await?.ok_or(UserError::Missing(id))
    }

    pub(crate) async fn create(&self, input: CreateUser) -> Result<User, UserError> {
        let created = sqlx::query_as("INSERT INTO users (email, name) VALUES (?1, ?2) RETURNING id, email, name");

        Ok(created.bind(input.email).bind(input.name).fetch_one(&self.0).await?)
    }

    /// Changes the fields sent, in one statement: two changes at once cannot undo each other.
    pub(crate) async fn update(&self, id: i64, input: UpdateUser) -> Result<User, UserError> {
        let statement = "UPDATE users SET email = COALESCE(?1, email), name = COALESCE(?2, name) WHERE id = ?3 \
                         RETURNING id, email, name";
        let changed = sqlx::query_as(statement).bind(input.email).bind(input.name).bind(id);

        changed.fetch_optional(&self.0).await?.ok_or(UserError::Missing(id))
    }

    pub(crate) async fn delete(&self, id: i64) -> Result<(), UserError> {
        let deleted = sqlx::query("DELETE FROM users WHERE id = ?1").bind(id).execute(&self.0).await?;

        if deleted.rows_affected() == 0 { Err(UserError::Missing(id)) } else { Ok(()) }
    }
}

impl Sort {
    /// The query of a page in this order: the text of a query never holds a value that a client sent.
    const fn statement(self) -> &'static str {
        match self {
            Self::Id => {
                "SELECT id, email, name FROM users WHERE ?1 IS NULL OR name = ?1 ORDER BY id LIMIT ?2 OFFSET ?3"
            }
            Self::NewestFirst => {
                "SELECT id, email, name FROM users WHERE ?1 IS NULL OR name = ?1 ORDER BY id DESC LIMIT ?2 OFFSET ?3"
            }
            Self::Name => {
                "SELECT id, email, name FROM users WHERE ?1 IS NULL OR name = ?1 ORDER BY name, id LIMIT ?2 OFFSET ?3"
            }
        }
    }
}

/// The email is the only unique column of a user.
impl From<sqlx::Error> for UserError {
    fn from(error: sqlx::Error) -> Self {
        let taken = error.as_database_error().is_some_and(DatabaseError::is_unique_violation);

        if taken { Self::EmailTaken } else { Self::Database(error) }
    }
}
