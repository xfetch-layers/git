use serde_json::json;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::validate::validate_commit;

pub(crate) fn commit(args: &[String]) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut free = false;
    let mut words = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--free" => free = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(commit_help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", commit_help()));
            }
            value => words.push(value.to_string()),
        }
    }
    if words.is_empty() {
        return Err(format!("missing commit message\n\n{}", commit_help()));
    }
    let message = words.join(" ");
    let errors = validate_commit(&message, free);

    let value = json!({
        "valid": errors.is_empty(),
        "message": message.lines().next().unwrap_or(""),
        "errors": errors,
    });
    let output = if json_output {
        to_json(&value)?
    } else if errors.is_empty() {
        format!("valid: {}", message.lines().next().unwrap_or(""))
    } else {
        let mut text = "invalid commit message\n".to_string();
        for error in &errors {
            text.push_str(&format!("- {error}\n"));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if errors.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn commit_help() -> String {
    "Usage: xfetch git commit <message> [--free] [--json]\n\nValidate a commit message (Conventional Commits by default).\n\nOptions:\n  --free    Only check structure (length, trailing period)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
