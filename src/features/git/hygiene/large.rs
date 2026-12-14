use std::cmp::Reverse;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::{human_bytes, resolve};

use super::super::context::Git;

pub(crate) fn large(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut limit = 20usize;
    let mut threshold_kb = 512u64;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(large_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", large_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", large_help()))?;
            }
            "--threshold" => {
                index += 1;
                threshold_kb = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--threshold needs KiB\n\n{}", large_help()))?;
            }
            value if value.starts_with("--threshold=") => {
                threshold_kb = value["--threshold=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --threshold\n\n{}", large_help()))?;
            }
            other => return Err(format!("unknown argument '{other}'\n\n{}", large_help())),
        }
        index += 1;
    }

    let git = Git { cwd };
    git.root()?;
    let files = git.tracked_files()?;
    let threshold = threshold_kb.saturating_mul(1024);
    let mut total_bytes = 0u64;
    let mut matches = Vec::new();
    for file in &files {
        let path = resolve(cwd, file);
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        let size = metadata.len();
        total_bytes += size;
        if size >= threshold {
            matches.push((file.clone(), size));
        }
    }
    matches.sort_by_key(|(_, size)| Reverse(*size));
    matches.truncate(limit);

    let value = json!({
        "tracked_files": files.len(),
        "threshold_bytes": threshold,
        "total_bytes": total_bytes,
        "files": matches.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else if matches.is_empty() {
        format!(
            "no tracked files at or above {} KiB ({} tracked, {} total)",
            threshold_kb,
            files.len(),
            human_bytes(total_bytes)
        )
    } else {
        let mut text = format!(
            "threshold: {} KiB  tracked: {}  total: {}\n\n",
            threshold_kb,
            files.len(),
            human_bytes(total_bytes)
        );
        for (path, size) in &matches {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn large_help() -> String {
    "Usage: xfetch git large [--limit N] [--threshold KiB] [--json]\n\nList the largest tracked files above a threshold.\n\nOptions:\n  --limit <N>       Number of files to show (default: 20)\n  --threshold <KiB> Minimum size in KiB (default: 512)\n  --json            Print a JSON object\n  -h, --help\n".to_string()
}
