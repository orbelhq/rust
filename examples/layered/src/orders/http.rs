//! The routes of the orders, and the JSON that they read and answer.

mod handlers;
mod params;
mod response;
mod routes;

pub(crate) use routes::routes;
