use std::time::Duration;

use serde_json::Value;

use super::parse::Repository;

const API_BASE: &str = "https://api.github.com/repos";
const REQUEST_TIMEOUT_MS: u64 = 5_000;
const MAX_BODY_BYTES: u64 = 256 * 1024;

pub(super) struct Fetched {
    repository: Value,
    languages: Option<Value>,
}

impl Fetched {
    pub(super) fn repository(&self) -> &Value {
        &self.repository
    }

    pub(super) fn languages(&self) -> Option<&Value> {
        self.languages.as_ref()
    }
}

pub(super) fn fetch(repository: &Repository) -> Result<Fetched, String> {
    let agent = agent();
    let token = token();
    let base = format!("{API_BASE}/{}", repository.api_path());
    let repository = get_json(&agent, &base, token.as_deref())?;
    let languages = get_json(&agent, &format!("{base}/languages"), token.as_deref()).ok();
    Ok(Fetched {
        repository,
        languages,
    })
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(concat!("xfetch-layer-git/", env!("CARGO_PKG_VERSION")))
        .max_redirects(5)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_millis(REQUEST_TIMEOUT_MS)))
        .build()
        .into()
}

fn token() -> Option<String> {
    std::env::var("GH_TOKEN")
        .or_else(|_| std::env::var("GITHUB_TOKEN"))
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn get_json(agent: &ureq::Agent, url: &str, token: Option<&str>) -> Result<Value, String> {
    let mut request = agent
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = token {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let mut response = request
        .call()
        .map_err(|err| format!("request to '{url}' failed: {err}"))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        if status == 403 {
            return Err(format!(
                "'{url}' returned HTTP 403 (rate limit?). Set GH_TOKEN or GITHUB_TOKEN and try again."
            ));
        }
        return Err(format!("'{url}' returned HTTP {status}"));
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY_BYTES)
        .read_to_string()
        .map_err(|err| format!("cannot read '{url}': {err}"))?;
    serde_json::from_str(&body).map_err(|err| format!("invalid JSON from '{url}': {err}"))
}
