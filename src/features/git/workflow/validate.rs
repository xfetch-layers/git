use super::super::classify::classify;

pub(super) fn validate_commit(message: &str, free: bool) -> Vec<String> {
    let mut errors = Vec::new();
    let subject = message.lines().next().unwrap_or("").trim();
    if subject.is_empty() {
        errors.push("subject line is empty".to_string());
        return errors;
    }
    if subject.chars().count() > 72 {
        errors.push(format!(
            "subject is {} characters (maximum 72)",
            subject.chars().count()
        ));
    }
    if subject.ends_with('.') {
        errors.push("subject must not end with a period".to_string());
    }
    if free {
        return errors;
    }
    let Some((header, description)) = subject.split_once(": ") else {
        errors.push("expected 'type(scope): description'".to_string());
        return errors;
    };
    if description.trim().is_empty() {
        errors.push("description after ': ' is empty".to_string());
    }
    let header = header.trim_end_matches('!');
    let (kind, scope) = match header.split_once('(') {
        Some((kind, rest)) => match rest.strip_suffix(')') {
            Some(scope) => (kind, Some(scope)),
            None => {
                errors.push("scope must be closed with ')'".to_string());
                (header, None)
            }
        },
        None => (header, None),
    };
    if !is_known_type(kind) {
        errors.push(format!(
            "unknown commit type '{kind}' (expected one of feat, fix, docs, style, refactor, perf, test, build, ci, chore, revert)"
        ));
    }
    if let Some(scope) = scope {
        if scope.is_empty() {
            errors.push("scope must not be empty".to_string());
        } else if !scope
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
        {
            errors.push("scope must be lowercase alphanumeric, '-', '_' or '.'".to_string());
        }
    }
    errors
}

fn is_known_type(kind: &str) -> bool {
    matches!(
        classify(&format!("{kind}: x")),
        "feat"
            | "fix"
            | "docs"
            | "style"
            | "refactor"
            | "perf"
            | "test"
            | "build"
            | "ci"
            | "chore"
            | "revert"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_conventional_commit() {
        assert!(validate_commit("feat(cli): add branch summary", false).is_empty());
    }

    #[test]
    fn rejects_unknown_type() {
        let errors = validate_commit("update: something", false);
        assert!(
            errors
                .iter()
                .any(|error| error.contains("unknown commit type"))
        );
    }

    #[test]
    fn rejects_long_subject_and_period() {
        let long = format!("feat: {}", "x".repeat(80));
        assert!(
            validate_commit(&long, true)
                .iter()
                .any(|error| error.contains("maximum 72"))
        );
        assert!(
            validate_commit("fix: done.", true)
                .iter()
                .any(|error| error.contains("period"))
        );
    }
}
