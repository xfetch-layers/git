use std::cmp::Reverse;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;

#[derive(Debug, PartialEq, Eq)]
struct NumStat {
    path: String,
    additions: Option<u64>,
    deletions: Option<u64>,
}

pub(crate) fn diffstat(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut reference = None;
    let mut limit = 20usize;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(diffstat_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", diffstat_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", diffstat_help()))?;
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", diffstat_help()));
            }
            value => {
                if reference.is_some() {
                    return Err(format!(
                        "only one reference is accepted\n\n{}",
                        diffstat_help()
                    ));
                }
                reference = Some(value.to_string());
            }
        }
        index += 1;
    }
    limit = limit.clamp(1, 500);

    let git = Git { cwd };
    git.root()?;
    let head_exists = git
        .ok(&["rev-parse", "--verify", "--quiet", "HEAD"])
        .is_some();
    let range = reference.map(|value| format!("{value}..HEAD"));
    let mut command = vec!["diff", "--numstat", "--no-renames", "-z"];
    let label = match &range {
        Some(range) => {
            command.push(range.as_str());
            range.clone()
        }
        None if head_exists => {
            command.push("HEAD");
            "working tree vs HEAD".to_string()
        }
        None => "working tree".to_string(),
    };
    let raw = git.run(&command)?;
    let entries = parse_numstat(&raw);
    let mut additions = 0u64;
    let mut deletions = 0u64;
    let mut binary = 0usize;
    for entry in &entries {
        match (entry.additions, entry.deletions) {
            (Some(added), Some(deleted)) => {
                additions += added;
                deletions += deleted;
            }
            _ => binary += 1,
        }
    }
    let mut files: Vec<&NumStat> = entries.iter().collect();
    files.sort_by_key(|entry| Reverse(entry.additions.unwrap_or(0) + entry.deletions.unwrap_or(0)));
    files.truncate(limit);

    let value = json!({
        "range": label,
        "files_changed": entries.len(),
        "additions": additions,
        "deletions": deletions,
        "binary": binary,
        "files": files.iter().map(|entry| json!({
            "path": entry.path,
            "additions": entry.additions,
            "deletions": entry.deletions,
            "binary": entry.additions.is_none() || entry.deletions.is_none(),
        })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "range: {label}\nfiles changed: {}\nadditions: {additions}\ndeletions: {deletions}\nbinary: {binary}\n",
            entries.len()
        );
        if files.is_empty() {
            text.push_str("\nno changed files");
        } else {
            text.push('\n');
            for entry in &files {
                match (entry.additions, entry.deletions) {
                    (Some(added), Some(deleted)) => {
                        text.push_str(&format!("{added:>6}+ {deleted:>6}-  {}\n", entry.path));
                    }
                    _ => text.push_str(&format!("     binary  {}\n", entry.path)),
                }
            }
            text.truncate(text.trim_end().len());
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

fn parse_numstat(output: &str) -> Vec<NumStat> {
    output
        .split('\0')
        .filter(|record| !record.is_empty())
        .take(5_000)
        .filter_map(|record| {
            let mut fields = record.splitn(3, '\t');
            let additions = fields.next()?;
            let deletions = fields.next()?;
            let path = fields.next()?;
            if path.is_empty() {
                return None;
            }
            Some(NumStat {
                path: path.to_string(),
                additions: additions.parse().ok(),
                deletions: deletions.parse().ok(),
            })
        })
        .collect()
}

fn diffstat_help() -> String {
    "Usage: xfetch git diffstat [<ref>] [--limit N] [--json]\n\nSummarise changed files and lines since a ref, or the working tree.\n\nOptions:\n  --limit <N>  Number of files to show (default: 20)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numstat_records() {
        let parsed = parse_numstat("3\t1\tsrc/main.rs\0-\t-\tassets/logo.png\0");
        assert_eq!(
            parsed,
            vec![
                NumStat {
                    path: "src/main.rs".to_string(),
                    additions: Some(3),
                    deletions: Some(1),
                },
                NumStat {
                    path: "assets/logo.png".to_string(),
                    additions: None,
                    deletions: None,
                },
            ]
        );
    }
}
