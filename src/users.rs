//! The users: `application` holds the model and its use cases, `interface` the handlers of their routes.

mod application;
mod interface;

pub(crate) use application::Users;
pub(crate) use interface::{create, delete, list, show, update};
