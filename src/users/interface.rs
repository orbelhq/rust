use orbel::{
    Body, Created, NoContent, Page, Paging, Path, Precondition, Problem, Query, Resource, Result, Router, StatusCode,
    Target,
};
use serde::Serialize;

use super::application::{CreateUser, ListUsers, UpdateUser, User, UserError, Users};

/// The JSON of a user: the public contract of the API.
#[derive(Debug, Serialize)]
struct UserResponse {
    id: u64,
    email: String,
    name: String,
}

/// The routes of the users, under the prefix that the version gives them.
pub(crate) fn routes(users: Users) -> Router<Users> {
    Router::new(users).get("", list).post("", create).get("/{id}", show).patch("/{id}", update).delete("/{id}", delete)
}

async fn list(users: Users, Query(query): Query<ListUsers>, paging: Paging) -> Result<Page<UserResponse>> {
    Ok(users.list(&query, paging).map(UserResponse::from))
}

async fn show(users: Users, Path(id): Path<u64>) -> Result<Resource<UserResponse>> {
    Ok(Resource(users.find(id)?.into()))
}

async fn create(users: Users, target: Target, Body(input): Body<CreateUser>) -> Result<Created<UserResponse>> {
    let user = users.create(input)?;

    Ok(Created::new(target.member(user.id), user.into()))
}

/// Changes the fields sent, unless `If-Match` names another version than the current one.
async fn update(
    users: Users,
    Path(id): Path<u64>,
    precondition: Precondition,
    Body(input): Body<UpdateUser>,
) -> Result<Resource<UserResponse>> {
    precondition.check(&UserResponse::from(users.find(id)?))?;

    Ok(Resource(users.update(id, input)?.into()))
}

async fn delete(users: Users, Path(id): Path<u64>, precondition: Precondition) -> Result<NoContent> {
    precondition.check(&UserResponse::from(users.find(id)?))?;
    users.delete(id)?;

    Ok(NoContent)
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self { id: user.id, email: user.email, name: user.name }
    }
}

impl From<UserError> for Problem {
    fn from(error: UserError) -> Self {
        let status = match error {
            UserError::Missing(_) => StatusCode::NOT_FOUND,
            UserError::EmailTaken => StatusCode::CONFLICT,
        };

        Self::new(status, error.to_string())
    }
}
