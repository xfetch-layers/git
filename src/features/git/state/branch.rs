use std::collections::HashSet;

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::unix_now;

use super::super::context::{Git, default_branch, parse_counts};

const STALE_AFTER_SECS: u64 = 30 * 24 * 60 * 60;

pub(crate) fn branch(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(branch_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", branch_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let current = git
        .run(&["rev-parse", "--abbrev-ref", "HEAD"])
        .unwrap_or_default();
    let default = default_branch(&git);
    let merged: HashSet<String> = git
        .ok(&["branch", "--merged", &default, "--format=%(refname:short)"])
        .map(|output| output.lines().map(str::to_string).collect())
        .unwrap_or_default();
    let raw = git.run(&[
        "for-each-ref",
        "--format=%(refname:short)%09%(upstream:short)%09%(committerdate:unix)",
        "refs/heads",
    ])?;
    let now = unix_now();
    let mut branches = Vec::new();
    for line in raw.lines().take(200) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        let upstream = fields.next().unwrap_or("").to_string();
        let last_commit = fields.next().and_then(|value| value.parse::<u64>().ok());
        let (ahead, behind) = if upstream.is_empty() {
            (0, 0)
        } else {
            match git.run(&[
                "rev-list",
                "--left-right",
                "--count",
                &format!("{name}...{upstream}"),
            ]) {
                Ok(value) => parse_counts(&value),
                Err(_) => (0, 0),
            }
        };
        let is_default = name == default;
        let is_current = name == current;
        let merged_flag = merged.contains(&name);
        let stale = !is_default
            && !is_current
            && last_commit.is_some_and(|stamp| now.saturating_sub(stamp) > STALE_AFTER_SECS);
        branches.push(json!({
            "name": name,
            "current": is_current,
            "default": is_default,
            "upstream": if upstream.is_empty() { Value::Null } else { Value::String(upstream) },
            "ahead": ahead,
            "behind": behind,
            "merged": merged_flag,
            "stale": stale,
            "last_commit_unix": last_commit,
        }));
    }

    let value = json!({
        "current": current,
        "default": default,
        "count": branches.len(),
        "branches": branches,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        text.push_str(&format!("current: {current}\ndefault: {default}\n\n"));
        if branches.is_empty() {
            text.push_str("no local branches");
        } else {
            for branch in &branches {
                let name = branch["name"].as_str().unwrap_or("");
                let mut markers = String::new();
                if branch["current"].as_bool().unwrap_or(false) {
                    markers.push('*');
                }
                if branch["merged"].as_bool().unwrap_or(false) {
                    markers.push('m');
                }
                if branch["stale"].as_bool().unwrap_or(false) {
                    markers.push('s');
                }
                let ahead = branch["ahead"].as_u64().unwrap_or(0);
                let behind = branch["behind"].as_u64().unwrap_or(0);
                text.push_str(&format!("{name:<28} {markers:<4} +{ahead} -{behind}\n"));
            }
            text.trim_end().to_string();
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

fn branch_help() -> String {
    "Usage: xfetch git branch [--json]\n\nList local branches with upstream, ahead/behind, merged and stale markers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
