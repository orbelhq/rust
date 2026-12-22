mod routes;

use orbel::{
    Created, Json, NoContent, Page, Paging, Path, Precondition, Problem, Query, Resource, Result, State, StatusCode,
    Target,
};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

pub(crate) use self::routes::routes;
use super::application::{CreateUser, ListUsers, UpdateUser, UserError, Users};
use super::domain::{User, UserRefusal};

/// The JSON of a user: the public contract of the API.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct UserResponse {
    id: i64,
    email: String,
    name: String,
    active: bool,
}

pub(crate) async fn list(
    State(users): State<Users>,
    Query(query): Query<ListUsers>,
    paging: Paging,
) -> Result<Page<UserResponse>> {
    Ok(users.list(query, paging).await?.map(UserResponse::from))
}

pub(crate) async fn show(State(users): State<Users>, Path(id): Path<i64>) -> Result<Resource<UserResponse>> {
    Ok(Resource(users.find(id).await?.into()))
}

pub(crate) async fn create(
    State(users): State<Users>,
    target: Target,
    Json(input): Json<CreateUser>,
) -> Result<Created<UserResponse>> {
    let user = users.create(input).await?;
    tracing::info!(user.id, "user created");

    Ok(Created::new(target.member(user.id), user.into()))
}

/// Changes the fields sent, unless `If-Match` names another version than the stored one.
pub(crate) async fn update(
    State(users): State<Users>,
    Path(id): Path<i64>,
    precondition: Precondition,
    Json(input): Json<UpdateUser>,
) -> Result<Resource<UserResponse>> {
    Ok(Resource(users.update(id, input, unchanged(precondition)).await?.into()))
}

pub(crate) async fn deactivate(State(users): State<Users>, Path(id): Path<i64>) -> Result<NoContent> {
    users.deactivate(id).await?;

    Ok(NoContent)
}

pub(crate) async fn delete(
    State(users): State<Users>,
    Path(id): Path<i64>,
    precondition: Precondition,
) -> Result<NoContent> {
    users.delete(id, unchanged(precondition)).await?;

    Ok(NoContent)
}

/// Refuses the stored user when `If-Match` names another version, as the API shows it.
fn unchanged(precondition: Precondition) -> impl FnOnce(&User) -> Result<()> {
    move |stored| precondition.check(&UserResponse::from(stored.clone()))
}

/// The same answer as an email that breaks a rule of its schema.
fn email_taken() -> Problem {
    let errors = json!({ "email": ["The email field is already taken."] });

    Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "The request is invalid.").with_extension("errors", errors)
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self { id: user.id, email: user.email, name: user.name, active: user.active }
    }
}

impl From<UserError> for Problem {
    fn from(error: UserError) -> Self {
        match error {
            UserError::Missing(id) => Self::new(StatusCode::NOT_FOUND, format!("User {id} does not exist.")),
            UserError::Refused(refusal) => refusal.into(),
            UserError::Storage(error) => error.into(),
        }
    }
}

impl From<UserRefusal> for Problem {
    fn from(refusal: UserRefusal) -> Self {
        match refusal {
            UserRefusal::EmailTaken => email_taken(),
            UserRefusal::AlreadyDeactivated => Self::new(StatusCode::CONFLICT, "The user is already deactivated."),
        }
    }
}
