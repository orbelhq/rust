//! The users: `application` holds the model and its use cases, `interface` the handlers of their routes, `seed`
//! the rows of development.

mod application;
mod interface;
mod seed;

pub(crate) use application::Users;
pub(crate) use interface::{create, delete, list, show, update};
pub(crate) use seed::seed;
