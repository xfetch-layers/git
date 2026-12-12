const KNOWN_TYPES: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

pub(crate) fn classify(subject: &str) -> &'static str {
    let Some((header, _)) = subject.split_once(": ") else {
        return "other";
    };
    let header = header.trim_end_matches('!');
    let kind = header.split('(').next().unwrap_or(header).trim();
    KNOWN_TYPES
        .iter()
        .find(|known| known.eq_ignore_ascii_case(kind))
        .copied()
        .unwrap_or("other")
}

pub(crate) fn heading(kind: &str) -> &'static str {
    match kind {
        "feat" => "Features",
        "fix" => "Bug fixes",
        "docs" => "Documentation",
        "style" => "Style",
        "refactor" => "Refactors",
        "perf" => "Performance",
        "test" => "Tests",
        "build" => "Build",
        "ci" => "CI",
        "chore" => "Chores",
        "revert" => "Reverts",
        _ => "Other changes",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_conventional_commits() {
        assert_eq!(classify("feat(cli): add summary"), "feat");
        assert_eq!(classify("fix: crash"), "fix");
        assert_eq!(classify("fix!: breaking"), "fix");
        assert_eq!(classify("update readme"), "other");
        assert_eq!(classify("chore: bump"), "chore");
    }

    #[test]
    fn labels_known_groups() {
        assert_eq!(heading("feat"), "Features");
        assert_eq!(heading("perf"), "Performance");
        assert_eq!(heading("nope"), "Other changes");
    }
}
