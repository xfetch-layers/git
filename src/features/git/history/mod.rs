use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::features::FeatureResult;

use super::super::to_json;
use super::context::{Git, latest_tag};

const MAX_COMMITS: usize = 500;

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

const KNOWN_TYPES: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

pub(crate) fn classify(subject: &str) -> &'static str {
    let Some((header, _)) = subject.split_once(": ") else {
        return "other";
    };
    let header = header.trim_end_matches('!');
    let kind = header.split('(').next().unwrap_or(header).trim();
    KNOWN_TYPES
        .iter()
        .find(|known| known.eq_ignore_ascii_case(kind))
        .copied()
        .unwrap_or("other")
}

fn heading(kind: &str) -> &'static str {
    match kind {
        "feat" => "Features",
        "fix" => "Bug fixes",
        "docs" => "Documentation",
        "style" => "Style",
        "refactor" => "Refactors",
        "perf" => "Performance",
        "test" => "Tests",
        "build" => "Build",
        "ci" => "CI",
        "chore" => "Chores",
        "revert" => "Reverts",
        _ => "Other changes",
    }
}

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

fn parse_shortlog(output: &str, limit: usize) -> Vec<Value> {
    output
        .lines()
        .take(limit)
        .filter_map(|line| {
            let line = line.trim_start();
            let (count, name) = line.split_once('\t').or_else(|| {
                let mut parts = line.splitn(2, char::is_whitespace);
                Some((parts.next()?, parts.next()?.trim()))
            })?;
            Some(json!({
                "commits": count.trim().parse::<u64>().unwrap_or(0),
                "author": name.trim(),
            }))
        })
        .collect()
}

fn diffstat_help() -> String {
    "Usage: xfetch git diffstat [<ref>] [--limit N] [--json]\n\nSummarise changed files and lines since a ref, or the working tree.\n\nOptions:\n  --limit <N>  Number of files to show (default: 20)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}

fn contributors_help() -> String {
    "Usage: xfetch git contributors [--since <ref>] [--limit N] [--json]\n\nList top authors by commit count.\n\nOptions:\n  --since <ref>  Reference to start from (default: all history)\n  --limit <N>    Number of authors to show (default: 20)\n  --json         Print a JSON object\n  -h, --help\n".to_string()
}

pub(crate) fn since_help() -> String {
    "Usage: xfetch git since [<ref>] [--json]\n\nSummarise commits, files and authors since a reference (default: latest tag).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn stash_help() -> String {
    "Usage: xfetch git stash [--json]\n\nList stash entries without printing diffs.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn changelog_help() -> String {
    "Usage: xfetch git changelog [--since <ref>] [--json]\n\nDraft a changelog from git history grouped by conventional commit type.\n\nOptions:\n  --since <ref>  Reference to start from (default: latest tag)\n  --json         Print a JSON object\n  -h, --help\n".to_string()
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

    #[test]
    fn parses_shortlog_authors() {
        let authors = parse_shortlog("  12\tAda Lovelace\n   3\tGrace Hopper\n", 20);
        assert_eq!(authors.len(), 2);
        assert_eq!(authors[0]["commits"], 12);
        assert_eq!(authors[0]["author"], "Ada Lovelace");
    }

    #[test]
    fn classifies_conventional_commits() {
        assert_eq!(classify("feat(cli): add summary"), "feat");
        assert_eq!(classify("fix: crash"), "fix");
        assert_eq!(classify("fix!: breaking"), "fix");
        assert_eq!(classify("update readme"), "other");
        assert_eq!(classify("chore: bump"), "chore");
    }
}
