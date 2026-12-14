use serde_json::Value;

pub(super) fn text(model: &Value) -> String {
    let languages = model["languages"]
        .as_array()
        .map(|entries| {
            entries
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "none".to_string());
    format!(
        "repo: {}\nauthor: {}\nlanguages: {}\nstars: {}\nforks: {}\nwatchers: {}\nopen issues: {}\nlicense: {}\nupdated: {}\nurl: {}\ndescription: {}",
        field(model, "repo"),
        field(model, "author"),
        languages,
        field(model, "stars"),
        field(model, "forks"),
        field(model, "watchers"),
        field(model, "open_issues"),
        field(model, "license"),
        field(model, "updated"),
        field(model, "url"),
        field(model, "description"),
    )
}

fn field(model: &Value, key: &str) -> String {
    match &model[key] {
        Value::String(value) => value.clone(),
        Value::Null => "none".to_string(),
        value => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn renders_all_fields() {
        let model = json!({
            "repo": "rust-lang/rust",
            "author": "rust-lang",
            "languages": ["Rust", "Shell"],
            "stars": 100,
            "forks": 20,
            "watchers": 5,
            "open_issues": 7,
            "license": "MIT",
            "updated": "2026-12-01T00:00:00Z",
            "url": "https://github.com/rust-lang/rust",
            "description": "A language",
        });
        let text = text(&model);
        assert!(text.contains("repo: rust-lang/rust"));
        assert!(text.contains("languages: Rust, Shell"));
        assert!(text.contains("open issues: 7"));
        assert!(text.contains("description: A language"));
    }

    #[test]
    fn renders_empty_languages_as_none() {
        let model = json!({ "languages": [], "repo": "a/b" });
        assert!(text(&model).contains("languages: none"));
    }
}
