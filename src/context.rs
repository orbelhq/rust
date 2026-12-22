use orbel::{Config, Storage};

/// What the domains are built from: the settings, and the storage that they share.
#[derive(Debug)]
pub(crate) struct Context {
    pub(crate) config: Config,
    pub(crate) storage: Storage,
}
