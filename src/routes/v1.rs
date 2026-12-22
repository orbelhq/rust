use orbel::{Router, Storage};

use crate::users::{self, Users};

/// Version 1 of the API, served under `/v1`: one line for each route.
///
/// The routes of the users are an example, open to anyone: before you put the API online, protect those that change
/// something with `.require_session()`, or remove them.
pub(super) fn routes(storage: &Storage) -> Router {
    Router::new()
        .get("/users", users::list)
        .summary("List the users")
        .post("/users", users::create)
        .summary("Create a user")
        .get("/users/{id}", users::show)
        .summary("Show a user")
        .patch("/users/{id}", users::update)
        .summary("Change a user")
        .delete("/users/{id}", users::delete)
        .summary("Delete a user")
        .with_state(Users::new(storage))
}
