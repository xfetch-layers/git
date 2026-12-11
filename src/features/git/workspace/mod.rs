use serde_json::json;

use crate::features::FeatureResult;

use super::super::to_json;
use super::context::Git;

const MAX_WORKTREES: usize = 100;
const MAX_SUBMODULES: usize = 500;

#[derive(Debug, Default, PartialEq, Eq)]
struct Worktree {
    path: String,
    head: String,
    branch: Option<String>,
    bare: bool,
    detached: bool,
    locked: bool,
    lock_reason: Option<String>,
    prunable: Option<String>,
}

pub(crate) fn worktrees(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(worktrees_help())),
            other => {
                return Err(format!(
                    "unknown argument '{other}'\n\n{}",
                    worktrees_help()
                ));
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git.run(&["worktree", "list", "--porcelain", "-z"])?;
    let entries = parse_worktrees(&raw);

    let value = json!({
        "count": entries.len(),
        "worktrees": entries.iter().map(|entry| json!({
            "path": entry.path,
            "head": entry.head,
            "branch": entry.branch,
            "bare": entry.bare,
            "detached": entry.detached,
            "locked": entry.locked,
            "lock_reason": entry.lock_reason,
            "prunable": entry.prunable,
        })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else if entries.is_empty() {
        "no worktrees".to_string()
    } else {
        let mut text = format!("worktrees: {}\n\n", entries.len());
        for entry in entries.iter().take(MAX_WORKTREES) {
            let branch = entry.branch.as_deref().unwrap_or("detached");
            let mut markers = Vec::new();
            if entry.bare {
                markers.push("bare");
            }
            if entry.locked {
                markers.push("locked");
            }
            if entry.prunable.is_some() {
                markers.push("prunable");
            }
            let marker = if markers.is_empty() {
                String::new()
            } else {
                format!(" [{}]", markers.join(", "))
            };
            text.push_str(&format!(
                "{}  {}  {}{marker}\n",
                entry.path,
                branch,
                short_head(&entry.head)
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn parse_worktrees(output: &str) -> Vec<Worktree> {
    let mut entries = Vec::new();
    let mut current: Option<Worktree> = None;
    for field in output.split('\0') {
        if field.is_empty() {
            if let Some(entry) = current.take() {
                entries.push(entry);
            }
            continue;
        }
        let (key, value) = field.split_once(' ').unwrap_or((field, ""));
        match key {
            "worktree" => {
                if let Some(entry) = current.take() {
                    entries.push(entry);
                }
                current = Some(Worktree {
                    path: value.to_string(),
                    ..Worktree::default()
                });
            }
            "HEAD" => {
                if let Some(entry) = current.as_mut() {
                    entry.head = value.to_string();
                }
            }
            "branch" => {
                if let Some(entry) = current.as_mut() {
                    entry.branch = Some(
                        value
                            .strip_prefix("refs/heads/")
                            .unwrap_or(value)
                            .to_string(),
                    );
                }
            }
            "bare" => {
                if let Some(entry) = current.as_mut() {
                    entry.bare = true;
                }
            }
            "detached" => {
                if let Some(entry) = current.as_mut() {
                    entry.detached = true;
                }
            }
            "locked" => {
                if let Some(entry) = current.as_mut() {
                    entry.locked = true;
                    if !value.is_empty() {
                        entry.lock_reason = Some(value.to_string());
                    }
                }
            }
            "prunable" => {
                if let Some(entry) = current.as_mut() {
                    entry.prunable = Some(value.to_string());
                }
            }
            _ => {}
        }
    }
    if let Some(entry) = current.take() {
        entries.push(entry);
    }
    entries.truncate(MAX_WORKTREES);
    entries
}

fn short_head(head: &str) -> &str {
    head.get(..7).unwrap_or(head)
}

#[derive(Debug, PartialEq, Eq)]
struct Submodule {
    path: String,
    commit: String,
    state: &'static str,
    describe: Option<String>,
}

pub(crate) fn submodules(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(submodules_help())),
            other => {
                return Err(format!(
                    "unknown argument '{other}'\n\n{}",
                    submodules_help()
                ));
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git.run(&["submodule", "status"])?;
    let entries = parse_submodules(&raw);

    let value = json!({
        "count": entries.len(),
        "submodules": entries.iter().map(|entry| json!({
            "path": entry.path,
            "commit": entry.commit,
            "state": entry.state,
            "describe": entry.describe,
        })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else if entries.is_empty() {
        "no submodules".to_string()
    } else {
        let mut text = format!("submodules: {}\n\n", entries.len());
        for entry in entries.iter().take(MAX_SUBMODULES) {
            text.push_str(&format!(
                "{}  {}  {}",
                entry.path,
                entry.state,
                short_head(&entry.commit)
            ));
            if let Some(describe) = &entry.describe {
                text.push_str(&format!("  ({describe})"));
            }
            text.push('\n');
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn parse_submodules(output: &str) -> Vec<Submodule> {
    output
        .lines()
        .filter(|line| !line.is_empty())
        .take(MAX_SUBMODULES)
        .filter_map(|line| {
            let marker = line.chars().next()?;
            let rest = line.get(marker.len_utf8()..)?;
            let (commit, rest) = rest.split_once(' ')?;
            if commit.is_empty() {
                return None;
            }
            let (path, describe) = match rest.rsplit_once(" (") {
                Some((path, describe)) if describe.ends_with(')') => (
                    path.to_string(),
                    Some(describe[..describe.len() - 1].to_string()),
                ),
                _ => (rest.to_string(), None),
            };
            let state = match marker {
                ' ' => "initialized",
                '-' => "uninitialized",
                '+' => "modified",
                'U' => "conflict",
                _ => "unknown",
            };
            Some(Submodule {
                path,
                commit: commit.to_string(),
                state,
                describe,
            })
        })
        .collect()
}

fn worktrees_help() -> String {
    "Usage: xfetch git worktrees [--json]\n\nList worktrees, their branch, commit and state.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn submodules_help() -> String {
    "Usage: xfetch git submodules [--json]\n\nList submodules, their commit and initialization state (offline).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_worktree_porcelain() {
        let raw = "worktree /tmp/repo\0HEAD 1234567890abcdef\0branch refs/heads/main\0\0worktree /tmp/wt\0HEAD abcdef1234567890\0detached\0locked reason\0\0";
        let entries = parse_worktrees(raw);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "/tmp/repo");
        assert_eq!(entries[0].branch.as_deref(), Some("main"));
        assert!(!entries[0].detached);
        assert_eq!(entries[1].path, "/tmp/wt");
        assert!(entries[1].detached);
        assert!(entries[1].locked);
        assert_eq!(entries[1].lock_reason.as_deref(), Some("reason"));
    }

    #[test]
    fn parses_submodule_status_markers() {
        let raw = " 1234567890abcdef path/one (v1.0.0)\n-abcdef1234567890 path/two\n+9999999999999999 path/three\nU1111111111111111 path/four\n";
        let entries = parse_submodules(raw);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].path, "path/one");
        assert_eq!(entries[0].state, "initialized");
        assert_eq!(entries[0].describe.as_deref(), Some("v1.0.0"));
        assert_eq!(entries[1].state, "uninitialized");
        assert_eq!(entries[2].state, "modified");
        assert_eq!(entries[3].state, "conflict");
    }
}
