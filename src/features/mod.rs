mod feature;
pub(crate) mod git;
mod layer;
pub(crate) mod util;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureResult {
    pub stdout: String,
    pub exit_code: i32,
}

impl FeatureResult {
    pub fn ok(stdout: impl Into<String>) -> Self {
        Self {
            stdout: stdout.into(),
            exit_code: 0,
        }
    }

    pub fn invalid(stdout: impl Into<String>) -> Self {
        Self {
            stdout: stdout.into(),
            exit_code: 2,
        }
    }
}

pub fn to_json(value: &serde_json::Value) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|err| err.to_string())
}

pub(crate) use layer::run;
