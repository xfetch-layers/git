use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::{Git, latest_tag};
use super::shortlog::parse_shortlog;

pub(crate) fn since(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut reference = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(since_help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", since_help()));
            }
            value => {
                if reference.is_some() {
                    return Err(format!(
                        "only one reference is accepted\n\n{}",
                        since_help()
                    ));
                }
                reference = Some(value.to_string());
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let reference = match reference {
        Some(reference) => reference,
        None => default_reference(&git),
    };
    let range = format!("{reference}..HEAD");
    let commits = git
        .run(&["rev-list", "--count", &range])
        .map_err(|error| format!("invalid reference '{reference}': {error}"))?
        .trim()
        .parse::<u64>()
        .unwrap_or(0);
    let files = git
        .ok(&["diff", "--name-only", &range])
        .map(|output| output.lines().filter(|line| !line.is_empty()).count())
        .unwrap_or(0);
    let authors: Vec<Value> = git
        .ok(&["shortlog", "-sn", &range])
        .map(|output| parse_shortlog(&output, 20))
        .unwrap_or_default();

    let value = json!({
        "from": reference,
        "range": range,
        "commits": commits,
        "files_changed": files,
        "authors": authors,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!("range: {range}\ncommits: {commits}\nfiles changed: {files}\n",);
        if authors.is_empty() {
            text.push_str("authors: none");
        } else {
            text.push_str("authors:\n");
            for author in &authors {
                text.push_str(&format!(
                    "  {} {}\n",
                    author["commits"].as_u64().unwrap_or(0),
                    author["author"].as_str().unwrap_or("")
                ));
            }
            text.truncate(text.trim_end().len());
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

fn default_reference(git: &Git) -> String {
    if let Some(tag) = latest_tag(git) {
        return tag;
    }
    if git
        .ok(&["rev-parse", "--verify", "--quiet", "HEAD~10"])
        .is_some()
    {
        return "HEAD~10".to_string();
    }
    git.ok(&["rev-list", "--max-parents=0", "HEAD"])
        .and_then(|output| output.lines().last().map(str::to_string))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "HEAD".to_string())
}

fn since_help() -> String {
    "Usage: xfetch git since [<ref>] [--json]\n\nSummarise commits, files and authors since a reference (default: latest tag).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    fn run_git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args([
                "-c",
                "user.email=test@example.com",
                "-c",
                "user.name=Tester",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(dir)
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }

    fn temp_repo(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-git-since-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        run_git(&dir, &["init", "-q"]);
        dir
    }

    #[test]
    fn default_reference_falls_back_to_the_root_commit() {
        let dir = temp_repo("root");
        std::fs::write(dir.join("a.txt"), "a\n").expect("write a");
        run_git(&dir, &["add", "a.txt"]);
        run_git(&dir, &["commit", "-q", "-m", "chore: init"]);
        let cwd = dir.to_string_lossy().into_owned();
        let git = Git {
            cwd: Some(cwd.as_str()),
        };
        let root = git
            .run(&["rev-list", "--max-parents=0", "HEAD"])
            .expect("root commit");
        assert_eq!(default_reference(&git), root);

        std::fs::write(dir.join("b.txt"), "b\n").expect("write b");
        run_git(&dir, &["add", "b.txt"]);
        run_git(&dir, &["commit", "-q", "-m", "feat: add b"]);

        let result = since(&["--json".to_string()], Some(&cwd)).expect("since");
        assert_eq!(result.exit_code, 0);
        let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
        assert_eq!(value["from"].as_str(), Some(root.as_str()));
        assert_eq!(
            value["range"].as_str(),
            Some(format!("{root}..HEAD").as_str())
        );
        assert_eq!(value["commits"], 1);
        assert_eq!(value["files_changed"], 1);
        std::fs::remove_dir_all(&dir).expect("remove temp dir");
    }
}
