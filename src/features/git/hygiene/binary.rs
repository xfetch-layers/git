use std::path::PathBuf;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;
use crate::features::util::{human_bytes, resolve};

use super::super::context::Git;
use super::sniff::is_binary;

const MAX_SCAN_FILES: usize = 5_000;

pub(crate) fn binary(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut limit = 50usize;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(binary_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", binary_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", binary_help()))?;
            }
            other => return Err(format!("unknown argument '{other}'\n\n{}", binary_help())),
        }
        index += 1;
    }

    let git = Git { cwd };
    git.root()?;
    let files = git.tracked_files()?;
    let mut matches = Vec::new();
    for file in files.iter().take(MAX_SCAN_FILES) {
        let path: PathBuf = resolve(cwd, file);
        let size = std::fs::metadata(&path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if is_binary(&path, file) {
            matches.push((file.clone(), size));
        }
        if matches.len() >= limit {
            break;
        }
    }

    let value = json!({
        "count": matches.len(),
        "scanned": files.len().min(MAX_SCAN_FILES),
        "files": matches.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else if matches.is_empty() {
        "no tracked binary files found".to_string()
    } else {
        let mut text = format!("tracked binary files: {}\n\n", matches.len());
        for (path, size) in &matches {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn binary_help() -> String {
    "Usage: xfetch git binary [--limit N] [--json]\n\nDetect tracked binary files by extension and content sniffing.\n\nOptions:\n  --limit <N>  Number of files to show (default: 50)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}
