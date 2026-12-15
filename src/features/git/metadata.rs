use xfetch_layer_api::LayerCommand;

use super::USAGE;

pub(crate) fn commands() -> Vec<LayerCommand> {
    let mut commands = vec![root_command()];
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
                "git release",
                "Check clean worktree and release tag",
                "xfetch git release <version> [--json]",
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
            (
                "git repo",
                "GitHub repository metadata with the predominant-language block-art logo",
                "xfetch git repo <owner/repo|url> [options]",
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

pub(crate) fn root_command() -> LayerCommand {
    LayerCommand {
        name: "git".to_string(),
        description: "Repository state, history and hygiene".to_string(),
        usage: USAGE.to_string(),
    }
}

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nRepository state, history and hygiene.\n\nCommands:\n  status           Repository, branch, commit, status and upstream\n  branch           Local branches with upstream, ahead/behind and markers\n  tags             Tags, latest tag and commits since it\n  release <version> Check clean worktree and release tag\n  conflicts        Files with unresolved merge conflicts\n  since [ref]      Commits, files and authors since a reference\n  stash            Stash entries\n  changelog        Draft a changelog from conventional commits\n  diffstat [ref]   Changed files and lines since a ref or the working tree\n  contributors     Top authors by commit count\n  commit <msg>     Validate a commit message\n  hooks            Git hooks and their state\n  tracked-ignored  Tracked files that match .gitignore\n  ignore <path>    Explain which .gitignore rule matches a path\n  large            Largest tracked files\n  binary           Tracked binary files\n  worktrees        Worktrees, branches and state\n  submodules       Submodules and their state\n  repo <owner/repo> GitHub metadata with the predominant-language logo\n\nRun 'xfetch git <command> --help' for command options.\n"
    )
}
