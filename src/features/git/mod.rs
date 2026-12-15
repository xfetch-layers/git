mod classify;
pub(crate) mod context;
mod dispatch;
mod history;
mod hygiene;
mod metadata;
mod remote;
mod state;
mod workflow;
mod workspace;

use xfetch_layer_api::LayerCommand;

use super::FeatureResult;
use super::feature::Feature;

pub(crate) const USAGE: &str = "xfetch git [status|branch|tags|release|conflicts|since|stash|changelog|diffstat|contributors|commit|hooks|tracked-ignored|ignore|large|binary|worktrees|submodules|repo]";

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
        dispatch::execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        metadata::root_command()
    }
}

pub(crate) use metadata::commands;
