use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::is_semver;

use super::super::context::Git;

pub(crate) fn tags(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(tags_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", tags_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git.run(&[
        "for-each-ref",
        "--sort=-creatordate",
        "--format=%(refname:short)%09%(objectname:short)%09%(creatordate:unix)",
        "refs/tags",
    ])?;
    let mut tags = Vec::new();
    for line in raw.lines().take(500) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        let commit = fields.next().unwrap_or("").to_string();
        let created = fields.next().and_then(|value| value.parse::<u64>().ok());
        tags.push(json!({
            "name": name,
            "commit": commit,
            "created_unix": created,
            "semver": is_semver(&name),
        }));
    }
    let latest = tags.first().cloned();
    let since_latest = match latest.as_ref().and_then(|tag| tag["name"].as_str()) {
        Some(tag) => git
            .ok(&["rev-list", "--count", &format!("{tag}..HEAD")])
            .and_then(|value| value.trim().parse::<u64>().ok()),
        None => git
            .ok(&["rev-list", "--count", "HEAD"])
            .and_then(|value| value.trim().parse::<u64>().ok()),
    };

    let value = json!({
        "count": tags.len(),
        "latest": latest.as_ref().map(|tag| tag["name"].clone()).unwrap_or(Value::Null),
        "commits_since_latest": since_latest,
        "tags": tags,
    });
    let output = if json_output {
        to_json(&value)?
    } else if tags.is_empty() {
        "no tags".to_string()
    } else {
        let mut text = String::new();
        let latest_name = value["latest"].as_str().unwrap_or("none");
        text.push_str(&format!(
            "tags: {}\nlatest: {latest_name}\ncommits since latest: {}\n\n",
            tags.len(),
            since_latest
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_string())
        ));
        for tag in &tags {
            let name = tag["name"].as_str().unwrap_or("");
            let semver = if tag["semver"].as_bool().unwrap_or(false) {
                "semver"
            } else {
                "other"
            };
            text.push_str(&format!("{name:<28} {semver}\n"));
        }
        text.trim_end().to_string()
    };
    Ok(FeatureResult::ok(output))
}

fn tags_help() -> String {
    "Usage: xfetch git tags [--json]\n\nList tags, the latest tag and commits since it.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
