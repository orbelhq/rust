use orbel::{Created, Json, NoContent, Page, Paging, Path, Precondition, Query, Resource, Result, State};

use super::params::{CreateParams, ListParams, UpdateParams};
use super::response::UserResponse;
use super::service::UserService;

/// A page of the users, filtered and sorted: `?name=Ada&sort=-id`.
pub(crate) async fn list(
    State(service): State<UserService>,
    paging: Paging,
    Query(params): Query<ListParams>,
) -> Result<Page<UserResponse>> {
    Ok(service.list(paging, params).await?.map(Into::into))
}

/// Shows a user. An unknown id answers 404 by itself.
pub(crate) async fn show(State(service): State<UserService>, Path(id): Path<i64>) -> Result<Resource<UserResponse>> {
    Ok(Resource(service.find(id).await?.into()))
}

/// Creates a user, and answers 201 with its location.
pub(crate) async fn create(
    State(service): State<UserService>,
    Json(params): Json<CreateParams>,
) -> Result<Created<UserResponse>> {
    Ok(Created::new(service.create(params).await?.into()))
}

/// Changes the fields sent, unless `If-Match` names another version of it.
pub(crate) async fn update(
    State(service): State<UserService>,
    Path(id): Path<i64>,
    precondition: Precondition,
    Json(params): Json<UpdateParams>,
) -> Result<Resource<UserResponse>> {
    let updated = service.update(id, params, precondition.on(UserResponse::from)).await?;

    Ok(Resource(updated.into()))
}

/// Deletes a user, unless `If-Match` names another version of it.
pub(crate) async fn delete(
    State(service): State<UserService>,
    Path(id): Path<i64>,
    precondition: Precondition,
) -> Result<NoContent> {
    service.delete(id, precondition.on(UserResponse::from)).await?;

    Ok(NoContent)
}

/// Deactivates a user, once: the second time answers 409.
pub(crate) async fn deactivate(
    State(service): State<UserService>,
    Path(id): Path<i64>,
) -> Result<Resource<UserResponse>> {
    Ok(Resource(service.deactivate(id).await?.into()))
}
