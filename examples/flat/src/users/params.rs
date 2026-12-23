use schemars::JsonSchema;
use serde::Deserialize;

/// What a request that creates a user must give.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateParams {
    #[schemars(length(max = 254), email)]
    pub(crate) email: String,
    #[schemars(length(min = 1, max = 80))]
    pub(crate) name: String,
}

/// What a change of a user may give: only the fields sent change.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct UpdateParams {
    #[schemars(length(max = 254), email)]
    pub(crate) email: Option<String>,
    #[schemars(length(min = 1, max = 80))]
    pub(crate) name: Option<String>,
}

/// How a list of users is filtered and sorted: `?name=Ada&sort=-id`.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct ListParams {
    pub(crate) name: Option<String>,
    #[schemars(extend("enum" = ["id", "-id", "name", "-name"]))]
    pub(crate) sort: Option<String>,
}
