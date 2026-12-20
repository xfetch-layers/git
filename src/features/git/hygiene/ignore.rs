use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;

#[derive(Debug, PartialEq, Eq)]
struct IgnoreMatch {
    path: String,
    rule: Option<String>,
}

pub(crate) fn ignore(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut literal = false;
    let mut paths = Vec::new();
    for arg in args {
        if literal {
            paths.push(arg.clone());
            continue;
        }
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(ignore_help())),
            "--" => literal = true,
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", ignore_help()));
            }
            value => paths.push(value.to_string()),
        }
    }
    if paths.is_empty() {
        return Err(format!("missing path\n\n{}", ignore_help()));
    }
    if paths.len() > 100 {
        return Err(format!("too many paths (maximum 100)\n\n{}", ignore_help()));
    }

    let git = Git { cwd };
    git.root()?;
    let query_paths: Vec<String> = paths.iter().map(|path| query_path(path)).collect();
    let mut command = vec![
        "-c",
        "core.quotepath=false",
        "check-ignore",
        "-v",
        "--non-matching",
        "--",
    ];
    command.extend(query_paths.iter().map(String::as_str));
    // `git check-ignore` exits 1 when none of the paths match an ignore rule.
    let raw = git.run_allowing(&command, &[1])?;
    let matches = parse_check_ignore(&raw);
    let entries: Vec<_> = paths
        .iter()
        .zip(query_paths.iter())
        .map(|(path, query)| {
            let rule = matches
                .iter()
                .find(|entry| entry.path == query.as_str())
                .and_then(|entry| entry.rule.clone());
            json!({ "path": path, "ignored": rule.is_some(), "rule": rule })
        })
        .collect();
    let ignored = entries
        .iter()
        .filter(|entry| entry["ignored"].as_bool().unwrap_or(false))
        .count();
    let value = json!({
        "checked": entries.len(),
        "ignored": ignored,
        "entries": entries,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!("checked: {}  ignored: {ignored}\n", entries.len());
        for entry in &entries {
            let path = entry["path"].as_str().unwrap_or("");
            if let Some(rule) = entry["rule"].as_str() {
                text.push_str(&format!("{path}  ignored by {rule}\n"));
            } else {
                text.push_str(&format!("{path}  not ignored\n"));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn query_path(path: &str) -> String {
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.to_string()
    }
}

fn parse_check_ignore(output: &str) -> Vec<IgnoreMatch> {
    output
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| match line.split_once('\t') {
            Some(("::", path)) => IgnoreMatch {
                path: path.to_string(),
                rule: None,
            },
            Some((rule, path)) => IgnoreMatch {
                path: path.to_string(),
                rule: Some(rule.to_string()),
            },
            None => IgnoreMatch {
                path: line.to_string(),
                rule: None,
            },
        })
        .collect()
}

fn ignore_help() -> String {
    "Usage: xfetch git ignore <path>... [--json]\n\nExplain which .gitignore rule matches a path.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ignore_matches() {
        let parsed = parse_check_ignore(".gitignore:1:target/\ttarget/a.log\n::\tkeep.txt\n");
        assert_eq!(
            parsed,
            vec![
                IgnoreMatch {
                    path: "target/a.log".to_string(),
                    rule: Some(".gitignore:1:target/".to_string()),
                },
                IgnoreMatch {
                    path: "keep.txt".to_string(),
                    rule: None,
                },
            ]
        );
    }

    #[test]
    fn normalizes_path_separators_only_on_windows() {
        let normalized = query_path(r"target\debug");
        if cfg!(windows) {
            assert_eq!(normalized, "target/debug");
        } else {
            assert_eq!(normalized, r"target\debug");
        }
    }

    #[cfg(windows)]
    #[test]
    fn resolves_backslash_paths_on_windows() {
        use std::process::Command;

        let dir = std::env::temp_dir().join(format!(
            "xfetch-git-ignore-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&dir)
            .status()
            .expect("run git init");
        assert!(status.success(), "git init failed");
        std::fs::write(dir.join(".gitignore"), "target/\n").expect("write gitignore");

        let cwd = dir.to_string_lossy().into_owned();
        let args = [r"target\debug".to_string(), "--json".to_string()];
        let result = ignore(&args, Some(&cwd)).expect("ignore result");
        let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
        assert_eq!(value["entries"][0]["ignored"].as_bool(), Some(true));
        assert_eq!(value["entries"][0]["path"].as_str(), Some(r"target\debug"));
        assert!(
            value["entries"][0]["rule"]
                .as_str()
                .is_some_and(|rule| rule.contains("target/"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
