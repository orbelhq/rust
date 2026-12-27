//! An API of one flat domain, the users: a file per role.

mod bootstrap;
mod users;

mod database {
    pub(crate) mod seeds {
        mod users;

        pub(crate) use users::users;
    }
}

pub use bootstrap::api;
