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

use orbel::Storage;

pub(crate) use application::{Users, seed};
pub(crate) use interface::{create, delete, list, show, update};

/// The use cases of the users kept in this storage.
pub(crate) fn service(storage: &Storage) -> Users {
    Users::new(infrastructure::table(storage))
}
