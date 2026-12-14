use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;

pub(crate) fn conflicts(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(conflicts_help())),
            other => {
                return Err(format!(
                    "unknown argument '{other}'\n\n{}",
                    conflicts_help()
                ));
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git.run(&["diff", "--name-only", "--diff-filter=U", "-z"])?;
    let files: Vec<String> = raw
        .split('\0')
        .filter(|path| !path.is_empty())
        .take(500)
        .map(str::to_string)
        .collect();
    let value = json!({ "count": files.len(), "files": files });
    let output = if json_output {
        to_json(&value)?
    } else if files.is_empty() {
        "no conflicts".to_string()
    } else {
        let mut text = format!("conflicts: {}\n\n", files.len());
        for file in &files {
            text.push_str(file);
            text.push('\n');
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn conflicts_help() -> String {
    "Usage: xfetch git conflicts [--json]\n\nList files with unresolved merge conflicts.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
