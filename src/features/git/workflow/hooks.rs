use std::path::Path;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::resolve;

use super::super::context::Git;

const HOOKS: &[&str] = &[
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "pre-merge-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "pre-receive",
    "update",
    "proc-receive",
    "post-receive",
    "post-update",
    "reference-transaction",
    "push-to-checkout",
    "pre-auto-gc",
    "post-rewrite",
    "sendemail-validate",
    "fsmonitor-watchman",
    "post-index-change",
];

pub(crate) fn hooks(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(hooks_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", hooks_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let hooks_path = git
        .run(&["rev-parse", "--git-path", "hooks"])
        .unwrap_or_else(|_| ".git/hooks".to_string());
    let hooks_dir = resolve(cwd, &hooks_path);
    let custom = git.ok(&["config", "--get", "core.hooksPath"]);

    let mut entries = Vec::new();
    let mut installed = 0;
    for name in HOOKS {
        let path = hooks_dir.join(name);
        let exists = path.is_file();
        let executable = exists && is_executable(&path);
        let sample = hooks_dir.join(format!("{name}.sample")).is_file();
        if exists {
            installed += 1;
        }
        entries.push(json!({
            "name": name,
            "installed": exists,
            "executable": executable,
            "sample": sample,
        }));
    }

    let value = json!({
        "hooks_dir": hooks_dir.display().to_string(),
        "custom_hooks_path": custom,
        "installed": installed,
        "available": HOOKS.len(),
        "hooks": entries,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "hooks dir: {}\ninstalled: {installed}/{}\n",
            hooks_dir.display(),
            HOOKS.len()
        );
        if let Some(custom) = value["custom_hooks_path"].as_str() {
            text.push_str(&format!("core.hooksPath: {custom}\n"));
        }
        text.push('\n');
        for entry in &entries {
            let name = entry["name"].as_str().unwrap_or("");
            let status = if entry["installed"].as_bool().unwrap_or(false) {
                if entry["executable"].as_bool().unwrap_or(false) {
                    "installed"
                } else {
                    "not executable"
                }
            } else if entry["sample"].as_bool().unwrap_or(false) {
                "sample only"
            } else {
                "missing"
            };
            text.push_str(&format!("{name:<24} {status}\n"));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        true
    }
}

fn hooks_help() -> String {
    "Usage: xfetch git hooks [--json]\n\nList git hooks, their installation state and permissions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
