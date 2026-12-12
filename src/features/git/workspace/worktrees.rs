use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::short_head;

use super::super::context::Git;

const MAX_WORKTREES: usize = 100;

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

fn worktrees_help() -> String {
    "Usage: xfetch git worktrees [--json]\n\nList worktrees, their branch, commit and state.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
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
}
