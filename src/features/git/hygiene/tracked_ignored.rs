use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;

pub(crate) fn tracked_ignored(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(tracked_ignored_help())),
            other => {
                return Err(format!(
                    "unknown argument '{other}'\n\n{}",
                    tracked_ignored_help()
                ));
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git
        .ok(&["ls-files", "-ci", "--exclude-standard"])
        .unwrap_or_default();
    let files: Vec<String> = raw
        .lines()
        .filter(|line| !line.is_empty())
        .take(500)
        .map(str::to_string)
        .collect();
    let value = json!({ "count": files.len(), "files": files });
    let output = if json_output {
        to_json(&value)?
    } else if files.is_empty() {
        "no tracked files match .gitignore".to_string()
    } else {
        let mut text = format!("tracked but ignored: {}\n\n", files.len());
        for file in &files {
            text.push_str(file);
            text.push('\n');
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn tracked_ignored_help() -> String {
    "Usage: xfetch git tracked-ignored [--json]\n\nList tracked files that match .gitignore.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
