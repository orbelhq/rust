//! A JSON API built with Orbel for Rust.
//!
//! Each domain is a module of this crate: `users.rs` is its façade, and `users/` holds its four layers, `interface.rs`,
//! `application.rs`, `domain.rs` and `infrastructure.rs`. `routes/api.rs` builds the API and lists the domains that
//! each version serves. `database/seeds/` holds the rows of each domain for development.

mod context;
mod users;

mod database {
    pub(crate) mod seeds {
        pub(crate) mod users;
    }
}

mod routes {
    pub(crate) mod api;
}

pub use routes::api::{api, migrations, seed};
