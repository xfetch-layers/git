mod args;
mod config;
mod fetch;
mod logo;
mod model;
mod parse;
mod render;

use crate::features::FeatureResult;
use crate::features::to_json;

pub(super) const HELP: &str = "Usage: xfetch git repo <owner/repo|url> [options]\n\nShow GitHub repository metadata (author, languages, stars) with the block-art logo of the predominant language.\n\nOptions:\n  --json        Print a JSON object\n  --logo        Show the language block art (default)\n  --no-logo     Hide the language block art\n  --glyphs      Prefix info lines with Nerd Font glyphs (default)\n  --no-glyphs   Disable glyphs\n  --gap N       Extra gap between logo and info (default: 12)\n  --width N     Layout width budget (default: $COLUMNS or 80)\n  -h, --help\n\nEnvironment:\n  XFETCH_GIT_LOGO=on|off\n  XFETCH_GIT_GLYPHS=on|off\n  XFETCH_GIT_GAP=N\n  XFETCH_GIT_WIDTH=N\n";

pub(crate) fn repo(args: &[String]) -> Result<FeatureResult, String> {
    let invocation = match args::parse(args)? {
        args::Options::Help => return Ok(FeatureResult::ok(HELP)),
        args::Options::Run(invocation) => invocation,
    };

    let repository = parse::parse(&invocation.source)?;
    let fetched = fetch::fetch(&repository)?;
    let model = model::build(fetched.repository(), fetched.languages());
    let output = if invocation.json {
        to_json(&model)?
    } else {
        render::text(&model, &config::Options::from_env(invocation.flags))
    };
    Ok(FeatureResult::ok(output))
}
