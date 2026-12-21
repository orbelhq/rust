use orbel::{
    Body, Created, NoContent, Page, Paging, Path, Precondition, Problem, Query, Resource, Result, Router, StatusCode,
    Target,
};
use schemars::JsonSchema;
use serde::Serialize;

use super::application::{CreateUser, ListUsers, UpdateUser, User, UserError, Users};

/// The JSON of a user: the public contract of the API.
#[derive(Debug, Serialize, JsonSchema)]
struct UserResponse {
    id: i64,
    email: String,
    name: String,
}

/// The routes of the users, under the prefix that the version gives them.
pub(crate) fn routes(users: Users) -> Router<Users> {
    Router::new(users)
        .get("", list)
        .summary("List the users")
        .post("", create)
        .summary("Create a user")
        .get("/{id}", show)
        .summary("Show a user")
        .patch("/{id}", update)
        .summary("Update a user")
        .delete("/{id}", delete)
        .summary("Delete a user")
}

async fn list(users: Users, Query(query): Query<ListUsers>, paging: Paging) -> Result<Page<UserResponse>> {
    Ok(users.list(&query, paging).await?.map(UserResponse::from))
}

async fn show(users: Users, Path(id): Path<i64>) -> Result<Resource<UserResponse>> {
    Ok(Resource(users.find(id).await?.into()))
}

async fn create(users: Users, target: Target, Body(input): Body<CreateUser>) -> Result<Created<UserResponse>> {
    let user = users.create(input).await?;

    Ok(Created::new(target.member(user.id), user.into()))
}

/// Changes the fields sent, unless `If-Match` names another version than the current one.
async fn update(
    users: Users,
    Path(id): Path<i64>,
    precondition: Precondition,
    Body(input): Body<UpdateUser>,
) -> Result<Resource<UserResponse>> {
    precondition.check(&UserResponse::from(users.find(id).await?))?;

    Ok(Resource(users.update(id, input).await?.into()))
}

async fn delete(users: Users, Path(id): Path<i64>, precondition: Precondition) -> Result<NoContent> {
    precondition.check(&UserResponse::from(users.find(id).await?))?;
    users.delete(id).await?;

    Ok(NoContent)
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self { id: user.id, email: user.email, name: user.name }
    }
}

impl From<UserError> for Problem {
    fn from(error: UserError) -> Self {
        match error {
            UserError::Missing(id) => Self::new(StatusCode::NOT_FOUND, format!("User {id} does not exist.")),
            UserError::EmailTaken => Self::new(StatusCode::CONFLICT, "The email is already taken."),
            UserError::Database(error) => error.into(),
        }
    }
}
