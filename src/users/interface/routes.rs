use orbel::Router;

use super::{create, delete, list, show, update};
use crate::users::application::Users;

/// The routes of the users: method, path and handler, then the summary. The handler gives the input and the output.
///
/// They are an example, open to anyone: before you put the API online, protect those that change something with
/// `.require_session()`, or remove them.
pub(crate) fn routes(service: Users) -> Router {
    Router::new()
        .get("/users", list)
        .summary("List the users")
        .post("/users", create)
        .summary("Create a user")
        .get("/users/{id}", show)
        .summary("Show a user")
        .patch("/users/{id}", update)
        .summary("Change a user")
        .delete("/users/{id}", delete)
        .summary("Delete a user")
        .with_state(service)
}
