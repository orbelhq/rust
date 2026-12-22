mod users;

use orbel::{Router, Storage};

/// The domains of version 1 of the API, served under `/v1`.
///
/// The routes of each are in a file of `v1/`, such as `v1/users.rs`.
const DOMAINS: &[fn(&Storage) -> Router] = &[users::routes];

/// The routes of version 1: those of each of its domains.
pub(super) fn routes(storage: &Storage) -> Router {
    DOMAINS.iter().fold(Router::new(), |router, routes| router.merge(routes(storage)))
}
