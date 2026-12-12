use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::short_head;

use super::super::context::Git;

const MAX_SUBMODULES: usize = 500;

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

fn submodules_help() -> String {
    "Usage: xfetch git submodules [--json]\n\nList submodules, their commit and initialization state (offline).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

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
