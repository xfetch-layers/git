pub(crate) mod context;
mod history;
mod hygiene;
mod state;
mod workflow;
mod workspace;

use xfetch_layer_api::LayerCommand;

use super::FeatureResult;
use super::feature::Feature;

pub(crate) const USAGE: &str = "xfetch git [status|branch|tags|conflicts|since|stash|changelog|diffstat|contributors|commit|hooks|tracked-ignored|ignore|large|binary|worktrees|submodules]";

pub(crate) struct GitFeature;

pub(crate) static FEATURE: GitFeature = GitFeature;

impl Feature for GitFeature {
    fn name(&self) -> &'static str {
        "git"
    }

    fn summary(&self) -> &'static str {
        "Repository state, history and hygiene"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "git".to_string(),
            description: "Repository state, history and hygiene".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

pub(crate) fn commands() -> Vec<LayerCommand> {
    let mut commands = vec![FEATURE.describe()];
    commands.extend(
        [
            (
                "git branch",
                "Local branches with upstream, ahead/behind and markers",
                "xfetch git branch [--json]",
            ),
            (
                "git tags",
                "Tags, latest tag and commits since it",
                "xfetch git tags [--json]",
            ),
            (
                "git conflicts",
                "Files with unresolved merge conflicts",
                "xfetch git conflicts [--json]",
            ),
            (
                "git since",
                "Commits, files and authors since a reference",
                "xfetch git since [<ref>] [--json]",
            ),
            ("git stash", "Stash entries", "xfetch git stash [--json]"),
            (
                "git changelog",
                "Draft a changelog from conventional commits",
                "xfetch git changelog [--since <ref>] [--json]",
            ),
            (
                "git diffstat",
                "Changed files and lines since a ref or the working tree",
                "xfetch git diffstat [<ref>] [--limit <N>] [--json]",
            ),
            (
                "git contributors",
                "Top authors by commit count",
                "xfetch git contributors [--since <ref>] [--limit <N>] [--json]",
            ),
            (
                "git commit",
                "Validate a commit message",
                "xfetch git commit <message> [--free] [--json]",
            ),
            (
                "git hooks",
                "Git hooks and their state",
                "xfetch git hooks [--json]",
            ),
            (
                "git tracked-ignored",
                "Tracked files that match .gitignore",
                "xfetch git tracked-ignored [--json]",
            ),
            (
                "git ignore",
                "Explain which .gitignore rule matches a path",
                "xfetch git ignore <path>... [--json]",
            ),
            (
                "git large",
                "Largest tracked files",
                "xfetch git large [--limit <N>] [--threshold <KiB>] [--json]",
            ),
            (
                "git binary",
                "Tracked binary files",
                "xfetch git binary [--limit <N>] [--json]",
            ),
            (
                "git worktrees",
                "Worktrees, branches and state",
                "xfetch git worktrees [--json]",
            ),
            (
                "git submodules",
                "Submodules and their state",
                "xfetch git submodules [--json]",
            ),
        ]
        .into_iter()
        .map(|(name, description, usage)| LayerCommand {
            name: name.to_string(),
            description: description.to_string(),
            usage: usage.to_string(),
        }),
    );
    commands
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return state::status(&[], cwd);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        return state::status(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "status" => state::status(rest, cwd),
        "branch" => state::branch(rest, cwd),
        "tags" => state::tags(rest, cwd),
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
        other => Err(format!("unknown git command '{other}'\n\n{}", help())),
    }
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nRepository state, history and hygiene.\n\nCommands:\n  status           Repository, branch, commit, status and upstream\n  branch           Local branches with upstream, ahead/behind and markers\n  tags             Tags, latest tag and commits since it\n  conflicts        Files with unresolved merge conflicts\n  since [ref]      Commits, files and authors since a reference\n  stash            Stash entries\n  changelog        Draft a changelog from conventional commits\n  diffstat [ref]   Changed files and lines since a ref or the working tree\n  contributors     Top authors by commit count\n  commit <msg>     Validate a commit message\n  hooks            Git hooks and their state\n  tracked-ignored  Tracked files that match .gitignore\n  ignore <path>    Explain which .gitignore rule matches a path\n  large            Largest tracked files\n  binary           Tracked binary files\n  worktrees        Worktrees, branches and state\n  submodules       Submodules and their state\n\nRun 'xfetch git <command> --help' for command options.\n"
    )
}
