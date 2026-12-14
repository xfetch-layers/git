pub(super) struct Repository {
    owner: String,
    name: String,
}

impl Repository {
    pub(super) fn api_path(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }
}

/// Accepts `owner/repo`, `https://github.com/owner/repo` and
/// `git@github.com:owner/repo.git`.
pub(super) fn parse(value: &str) -> Result<Repository, String> {
    let value = value.trim();
    let value = value
        .strip_prefix("https://github.com/")
        .or_else(|| value.strip_prefix("http://github.com/"))
        .or_else(|| value.strip_prefix("git@github.com:"))
        .unwrap_or(value);
    let mut parts = value.split('/').filter(|part| !part.is_empty());
    let owner = parts
        .next()
        .ok_or_else(|| format!("invalid repository '{}': expected owner/repo", value))?;
    let name = parts
        .next()
        .ok_or_else(|| format!("invalid repository '{}': expected owner/repo", value))?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    if parts.next().is_some() {
        return Err(format!(
            "invalid repository '{}': expected owner/repo",
            value
        ));
    }
    validate_part("owner", owner)?;
    validate_part("repository", name)?;
    Ok(Repository {
        owner: owner.to_string(),
        name: name.to_string(),
    })
}

fn validate_part(label: &str, value: &str) -> Result<(), String> {
    if value.is_empty() || value == "." || value == ".." || value.starts_with('-') {
        return Err(format!("invalid repository {label} '{value}'"));
    }
    if !value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(format!(
            "invalid repository {label} '{value}': only ASCII letters, digits, '.', '_' and '-' are allowed"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repository_forms() {
        for source in [
            "rust-lang/rust",
            "https://github.com/rust-lang/rust",
            "http://github.com/rust-lang/rust",
            "git@github.com:rust-lang/rust.git",
            " rust-lang/rust ",
        ] {
            let repository = parse(source).expect(source);
            assert_eq!(
                repository.api_path(),
                "rust-lang/rust",
                "failed for {source}"
            );
        }
    }

    #[test]
    fn rejects_invalid_repositories() {
        for source in [
            "",
            "rust-lang",
            "rust-lang/rust/extra",
            "../rust",
            "rust-lang/..",
            "rust-lang/ru st",
            "-rust/rust",
        ] {
            assert!(parse(source).is_err(), "accepted {source}");
        }
    }
}
