use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::classify::{classify, heading};
use super::super::context::{Git, latest_tag};

const MAX_COMMITS: usize = 500;

pub(crate) fn changelog(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut reference = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(changelog_help())),
            "--since" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--since needs a value\n\n{}", changelog_help()));
                };
                reference = Some(value.clone());
            }
            value if value.starts_with("--since=") => {
                reference = Some(value["--since=".len()..].to_string());
            }
            value if value.starts_with('-') => {
                return Err(format!(
                    "unknown argument '{value}'\n\n{}",
                    changelog_help()
                ));
            }
            value => reference = Some(value.to_string()),
        }
        index += 1;
    }

    let git = Git { cwd };
    git.root()?;
    let reference = reference.or_else(|| latest_tag(&git));
    let range = match &reference {
        Some(reference) => format!("{reference}..HEAD"),
        None => "HEAD".to_string(),
    };
    let raw = git.run(&[
        "log",
        &range,
        "-n",
        &MAX_COMMITS.to_string(),
        "--pretty=%h%x00%s%x00%an",
    ])?;

    let mut groups: BTreeMap<&'static str, Vec<Value>> = BTreeMap::new();
    let mut total = 0;
    for line in raw.lines().filter(|line| !line.is_empty()) {
        let mut fields = line.split('\0');
        let hash = fields.next().unwrap_or("").to_string();
        let subject = fields.next().unwrap_or("").to_string();
        let author = fields.next().unwrap_or("").to_string();
        let kind = classify(&subject);
        groups.entry(kind).or_default().push(json!({
            "hash": hash,
            "subject": subject,
            "author": author,
        }));
        total += 1;
    }

    let mut groups_value = Map::new();
    for (kind, commits) in &groups {
        groups_value.insert((*kind).to_string(), Value::Array(commits.clone()));
    }
    let value = json!({
        "from": reference,
        "range": range,
        "commits": total,
        "groups": Value::Object(groups_value),
    });

    if json_output {
        return Ok(FeatureResult::ok(to_json(&value)?));
    }

    let mut text = format!("# Changelog draft\n\nRange: {range} ({total} commits)\n",);
    if total == 0 {
        text.push_str("\nNo commits in range.\n");
    }
    for (kind, commits) in &groups {
        text.push_str(&format!("\n## {}\n\n", heading(kind)));
        for commit in commits {
            text.push_str(&format!(
                "- {} ({}, {})\n",
                commit["subject"].as_str().unwrap_or(""),
                commit["author"].as_str().unwrap_or(""),
                commit["hash"].as_str().unwrap_or("")
            ));
        }
    }
    Ok(FeatureResult::ok(text))
}

fn changelog_help() -> String {
    "Usage: xfetch git changelog [--since <ref>] [--json]\n\nDraft a changelog from git history grouped by conventional commit type.\n\nOptions:\n  --since <ref>  Reference to start from (default: latest tag)\n  --json         Print a JSON object\n  -h, --help\n".to_string()
}
