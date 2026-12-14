use crate::features::FeatureResult;
use crate::features::to_json;

use super::super::context::collect;

pub(crate) fn status(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut short = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--short" => short = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(status_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", status_help())),
        }
    }

    let context = collect(cwd)?;
    let output = if json_output {
        to_json(&context.json())?
    } else if short {
        context.short()
    } else {
        context.text()
    };
    Ok(FeatureResult::ok(output))
}

fn status_help() -> String {
    "Usage: xfetch git [status] [--json|--short]\n\nShow git repository context for the current project.\n\nOptions:\n  --json    Print a JSON object\n  --short   Print a one-line summary\n  -h, --help\n".to_string()
}
