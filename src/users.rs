//! The façade of the users.
//!
//! The other domains and the list of the routes use what it exports, and nothing else.
//!
//! `interface` holds their routes and handlers, `application` their use cases, `domain` their model and
//! `infrastructure` their table.

mod application;
mod domain;
mod infrastructure;
mod interface;

use orbel::{Router, Storage};

use crate::context::Context;

pub(crate) use application::{CreateUser, UserError, Users};

/// The use cases of the users kept in this storage.
pub(crate) fn service(storage: &Storage) -> Users {
    Users::new(infrastructure::table(storage))
}

/// The routes of the users, which `src/routes/api.rs` lists in a version.
pub(crate) fn routes(context: &Context) -> Router {
    interface::routes(service(&context.storage))
}
