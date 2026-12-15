use crate::features::FeatureResult;

use super::{history, hygiene, metadata, remote, state, workflow, workspace};

pub(crate) fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return state::status(&[], cwd);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(metadata::help()));
    }
    if first.starts_with('-') {
        return state::status(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "status" => state::status(rest, cwd),
        "branch" => state::branch(rest, cwd),
        "tags" => state::tags(rest, cwd),
        "release" => state::release(rest, cwd),
        "conflicts" => state::conflicts(rest, cwd),
        "since" => history::since(rest, cwd),
        "stash" => history::stash(rest, cwd),
        "changelog" => history::changelog(rest, cwd),
        "diffstat" => history::diffstat(rest, cwd),
        "contributors" => history::contributors(rest, cwd),
        "commit" => workflow::commit(rest),
        "hooks" => workflow::hooks(rest, cwd),
        "tracked-ignored" => hygiene::tracked_ignored(rest, cwd),
        "ignore" => hygiene::ignore(rest, cwd),
        "large" => hygiene::large(rest, cwd),
        "binary" => hygiene::binary(rest, cwd),
        "worktrees" => workspace::worktrees(rest, cwd),
        "submodules" => workspace::submodules(rest, cwd),
        "repo" => remote::repo(rest),
        other => Err(format!(
            "unknown git command '{other}'\n\n{}",
            metadata::help()
        )),
    }
}
