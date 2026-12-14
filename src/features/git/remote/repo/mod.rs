mod args;
mod fetch;
mod model;
mod parse;
mod render;

use crate::features::FeatureResult;
use crate::features::to_json;

pub(super) const HELP: &str = "Usage: xfetch git repo <owner/repo|url> [--json]\n\nShow GitHub repository metadata (author, languages, stars).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n";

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
        render::text(&model)
    };
    Ok(FeatureResult::ok(output))
}
