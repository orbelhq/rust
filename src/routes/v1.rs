use orbel::{Router, Storage};

/// Version 1 of the API, served under `/v1`: one line for each domain, whose routes are in a file of `src/routes/`.
pub(super) fn routes(storage: &Storage) -> Router {
    Router::new().merge(super::users::routes(storage))
}
