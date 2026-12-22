use orbel::{Router, Storage};

use crate::users;

/// The domains of version 1 of the API, served under `/v1`.
///
/// The routes of each are a function of this file, such as `users_routes`.
const DOMAINS: &[fn(&Storage) -> Router] = &[users_routes];

/// The routes of version 1: those of each of its domains.
pub(super) fn routes(storage: &Storage) -> Router {
    DOMAINS.iter().fold(Router::new(), |router, routes| router.merge(routes(storage)))
}

/// The routes of the users, an example.
///
/// They are open to anyone: before you put the API online, protect those that change something with
/// `.require_session()`, or remove them.
fn users_routes(storage: &Storage) -> Router {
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
        .with_state(users::service(storage))
}
