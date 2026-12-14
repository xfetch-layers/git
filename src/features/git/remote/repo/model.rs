use serde_json::{Value, json};

pub(super) fn build(repository: &Value, languages: Option<&Value>) -> Value {
    let full_name = string_field(repository, "full_name").unwrap_or_else(|| "unknown".to_string());
    let author = repository
        .get("owner")
        .and_then(|owner| owner.get("login"))
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let languages = languages.map(language_names).unwrap_or_default();
    let stars = number_field(repository, "stargazers_count");
    let forks = number_field(repository, "forks_count");
    let watchers = number_field(repository, "subscribers_count");
    let open_issues = number_field(repository, "open_issues_count");
    let license = repository
        .get("license")
        .and_then(|license| {
            license
                .get("spdx_id")
                .and_then(Value::as_str)
                .or_else(|| license.get("name").and_then(Value::as_str))
        })
        .unwrap_or("none");
    let updated = string_field(repository, "updated_at").unwrap_or_else(|| "unknown".to_string());
    let url = string_field(repository, "html_url").unwrap_or_else(|| "unknown".to_string());
    let description = string_field(repository, "description").unwrap_or_else(|| "none".to_string());

    json!({
        "repo": full_name,
        "author": author,
        "languages": languages,
        "stars": stars,
        "forks": forks,
        "watchers": watchers,
        "open_issues": open_issues,
        "license": license,
        "updated": updated,
        "url": url,
        "description": description,
    })
}

fn language_names(value: &Value) -> Vec<String> {
    let Some(languages) = value.as_object() else {
        return Vec::new();
    };
    let mut entries: Vec<(&str, u64)> = languages
        .iter()
        .filter_map(|(name, bytes)| Some((name.as_str(), bytes.as_u64()?)))
        .collect();
    entries.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
    entries
        .into_iter()
        .map(|(name, _)| name.to_string())
        .collect()
}

fn string_field(value: &Value, field: &str) -> Option<String> {
    value.get(field).and_then(Value::as_str).map(str::to_string)
}

fn number_field(value: &Value, field: &str) -> u64 {
    value.get(field).and_then(Value::as_u64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_languages_by_size_then_name() {
        let value = json!({ "Rust": 100, "Shell": 50, "Makefile": 50 });
        assert_eq!(
            language_names(&value),
            vec![
                "Rust".to_string(),
                "Makefile".to_string(),
                "Shell".to_string()
            ]
        );
        assert!(language_names(&json!(null)).is_empty());
        assert!(language_names(&json!({ "Rust": "big" })).is_empty());
    }

    #[test]
    fn builds_repository_model() {
        let repository = json!({
            "full_name": "rust-lang/rust",
            "owner": { "login": "rust-lang" },
            "stargazers_count": 100,
            "forks_count": 20,
            "subscribers_count": 5,
            "open_issues_count": 7,
            "license": { "spdx_id": "MIT" },
            "updated_at": "2026-12-01T00:00:00Z",
            "html_url": "https://github.com/rust-lang/rust",
            "description": "A language",
        });
        let languages = json!({ "Rust": 100, "Shell": 50 });
        let model = build(&repository, Some(&languages));

        assert_eq!(model["repo"], "rust-lang/rust");
        assert_eq!(model["author"], "rust-lang");
        assert_eq!(model["languages"], json!(["Rust", "Shell"]));
        assert_eq!(model["stars"], 100);
        assert_eq!(model["forks"], 20);
        assert_eq!(model["watchers"], 5);
        assert_eq!(model["open_issues"], 7);
        assert_eq!(model["license"], "MIT");
    }

    #[test]
    fn defaults_are_stable() {
        let model = build(&json!({}), None);
        assert_eq!(model["repo"], "unknown");
        assert_eq!(model["author"], "unknown");
        assert_eq!(model["languages"], json!([]));
        assert_eq!(model["stars"], 0);
        assert_eq!(model["license"], "none");
        assert_eq!(model["description"], "none");
    }
}
