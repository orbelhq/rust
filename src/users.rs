//! The façade of the users.
//!
//! The routes and the other domains use what it exports, and nothing else.
//!
//! `interface` holds the handlers of their routes, `application` their use cases, `domain` their model and
//! `infrastructure` their table.

mod application;
mod domain;
mod infrastructure;
mod interface;

use orbel::{Router, Storage};

pub(crate) use application::{Users, seed};

/// The use cases of the users kept in this storage.
pub(crate) fn service(storage: &Storage) -> Users {
    Users::new(infrastructure::table(storage))
}

/// The routes of the users, an example.
///
/// They are open to anyone: before you put the API online, protect those that change something with
/// `.require_session()`, or remove them.
pub(crate) fn routes(storage: &Storage) -> Router {
    Router::new()
        .get("/users", interface::list)
        .summary("List the users")
        .post("/users", interface::create)
        .summary("Create a user")
        .get("/users/{id}", interface::show)
        .summary("Show a user")
        .patch("/users/{id}", interface::update)
        .summary("Change a user")
        .delete("/users/{id}", interface::delete)
        .summary("Delete a user")
        .with_state(service(storage))
}
