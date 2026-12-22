use orbel::{Config, Storage};

/// What the domains are built from: the settings, and the services that several of them share.
///
/// Add here what a new domain needs, such as `Sessions`, `Uploads` or a `Cache`, and build it in `src/routes/api.rs`.
#[derive(Debug)]
pub(crate) struct Context {
    pub(crate) config: Config,
    pub(crate) storage: Storage,
}
