use orbel::{App, Routes, delete, get, patch, post};

use super::handlers;
use super::service::UserService;

/// The routes of the users: `src/bootstrap/routes.rs` lists them in a version.
///
/// They are an example, open to anyone: before you put the API online, protect those that change something with
/// `.require_session()`, or remove them.
pub(crate) fn routes(app: &App) -> Routes {
    Routes::new([
        get("/users", handlers::list).summary("List the users"),
        post("/users", handlers::create).summary("Create a user"),
        get("/users/{id}", handlers::show).summary("Show a user"),
        patch("/users/{id}", handlers::update).summary("Change a user"),
        delete("/users/{id}", handlers::delete).summary("Delete a user"),
        post("/users/{id}/deactivate", handlers::deactivate).summary("Deactivate a user"),
    ])
    .with_state(UserService::new(app.storage()))
}
