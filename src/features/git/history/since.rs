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
    let reference = reference
        .or_else(|| latest_tag(&git))
        .unwrap_or_else(|| "HEAD~10".to_string());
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

fn since_help() -> String {
    "Usage: xfetch git since [<ref>] [--json]\n\nSummarise commits, files and authors since a reference (default: latest tag).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
