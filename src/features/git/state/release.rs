use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::Git;

pub(crate) fn release(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut version = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(release_help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", release_help()));
            }
            value => {
                if version.is_some() {
                    return Err(format!(
                        "only one version is accepted\n\n{}",
                        release_help()
                    ));
                }
                version = Some(value.to_string());
            }
        }
    }
    let version = version.ok_or_else(|| format!("missing version\n\n{}", release_help()))?;
    if version.trim().is_empty() {
        return Err(format!("missing version\n\n{}", release_help()));
    }

    let git = Git { cwd };
    git.root()?;
    let status = git.run(&["status", "--porcelain"])?;
    let clean = status.trim().is_empty();
    let tag = candidate_tags(&version).into_iter().find(|tag| {
        git.run(&["rev-parse", "--verify", &format!("refs/tags/{tag}")])
            .is_ok()
    });
    let tag_exists = tag.is_some();

    let checks = vec![
        json!({
            "check": "git clean",
            "status": if clean { "ok" } else { "warn" },
            "detail": if clean { "clean" } else { "uncommitted changes" },
        }),
        json!({
            "check": "git tag",
            "status": if tag_exists { "ok" } else { "warn" },
            "detail": if tag_exists { "tag exists" } else { "tag missing" },
        }),
    ];
    let valid = clean && tag_exists;
    let value = json!({
        "version": version,
        "valid": valid,
        "clean": clean,
        "tag": tag,
        "checks": checks,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "version: {}\nvalid: {}\n\n",
            version,
            if valid { "yes" } else { "no" }
        );
        for entry in &checks {
            text.push_str(&format!(
                "[{}] {:<10} {}\n",
                entry["status"].as_str().unwrap_or(""),
                entry["check"].as_str().unwrap_or(""),
                entry["detail"].as_str().unwrap_or("")
            ));
        }
        text.trim_end().to_string()
    };
    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn candidate_tags(version: &str) -> [String; 2] {
    [format!("v{version}"), version.to_string()]
}

fn release_help() -> String {
    "Usage: xfetch git release <version> [--json]\n\nCheck Git release readiness: clean worktree and release tag.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_prefixed_and_plain_tags() {
        assert_eq!(
            candidate_tags("0.2.0"),
            ["v0.2.0".to_string(), "0.2.0".to_string()]
        );
    }
}
