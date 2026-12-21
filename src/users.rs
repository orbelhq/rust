//! The users: `application` holds the model and its use cases, `interface` the routes that show and change them.

mod application;
mod interface;

pub(crate) use application::Users;
pub(crate) use interface::routes;
