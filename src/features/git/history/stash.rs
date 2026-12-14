use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;

pub(crate) fn stash(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(stash_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", stash_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git
        .ok(&["stash", "list", "--format=%gd%x00%gs%x00%cr"])
        .unwrap_or_default();
    let entries: Vec<Value> = raw
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut fields = line.split('\0');
            json!({
                "ref": fields.next().unwrap_or(""),
                "message": fields.next().unwrap_or(""),
                "date": fields.next().unwrap_or(""),
            })
        })
        .collect();

    let value = json!({ "count": entries.len(), "entries": entries });
    let output = if json_output {
        to_json(&value)?
    } else if entries.is_empty() {
        "no stashes".to_string()
    } else {
        let mut text = format!("stashes: {}\n", entries.len());
        for entry in &entries {
            text.push_str(&format!(
                "{}  {}  ({})\n",
                entry["ref"].as_str().unwrap_or(""),
                entry["message"].as_str().unwrap_or(""),
                entry["date"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn stash_help() -> String {
    "Usage: xfetch git stash [--json]\n\nList stash entries without printing diffs.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
