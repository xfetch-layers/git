use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;
use super::shortlog::parse_shortlog;

pub(crate) fn contributors(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut reference = None;
    let mut limit = 20usize;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(contributors_help())),
            "--since" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--since needs a value\n\n{}", contributors_help()));
                };
                reference = Some(value.clone());
            }
            value if value.starts_with("--since=") => {
                reference = Some(value["--since=".len()..].to_string());
            }
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", contributors_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", contributors_help()))?;
            }
            value if value.starts_with('-') => {
                return Err(format!(
                    "unknown argument '{value}'\n\n{}",
                    contributors_help()
                ));
            }
            _ => {
                return Err(format!(
                    "unexpected argument '{}'\n\n{}",
                    args[index],
                    contributors_help()
                ));
            }
        }
        index += 1;
    }
    limit = limit.clamp(1, 500);

    let git = Git { cwd };
    git.root()?;
    let range = reference
        .map(|value| format!("{value}..HEAD"))
        .unwrap_or_else(|| "HEAD".to_string());
    let raw = git.run(&["shortlog", "-sn", &range])?;
    let authors = parse_shortlog(&raw, limit);
    let value = json!({
        "range": range,
        "count": authors.len(),
        "authors": authors,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!("range: {range}\nauthors: {}\n", authors.len());
        for author in &authors {
            text.push_str(&format!(
                "{:>6}  {}\n",
                author["commits"].as_u64().unwrap_or(0),
                author["author"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn contributors_help() -> String {
    "Usage: xfetch git contributors [--since <ref>] [--limit N] [--json]\n\nList top authors by commit count.\n\nOptions:\n  --since <ref>  Reference to start from (default: all history)\n  --limit <N>    Number of authors to show (default: 20)\n  --json         Print a JSON object\n  -h, --help\n".to_string()
}
