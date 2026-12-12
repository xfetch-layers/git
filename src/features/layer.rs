use std::io::Read;

use xfetch_layer_api::{
    LayerDescription, LayerOperation, LayerRequest, LayerResponse, parse_layer_request,
    write_layer_description, write_layer_response,
};

use super::feature::Feature;
use super::git;

pub(crate) fn run() {
    if let Err(err) = run_layer() {
        let response = LayerResponse {
            exit_code: 2,
            stderr: err,
            ..LayerResponse::default()
        };
        let _ = write_layer_response(&response);
        std::process::exit(2);
    }
}

fn run_layer() -> Result<(), String> {
    let request = read_request()?;
    match request.operation {
        LayerOperation::Command => command(&request),
        LayerOperation::Describe => describe(),
        LayerOperation::PreFetch | LayerOperation::PostRender => {
            write_layer_response(&LayerResponse::default())
        }
    }
}

fn read_request() -> Result<LayerRequest, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| format!("cannot read request: {err}"))?;
    parse_layer_request(&input)
}

fn command(request: &LayerRequest) -> Result<(), String> {
    let result = git::FEATURE.run(&request.argv, request.cwd.as_deref())?;
    write_layer_response(&LayerResponse {
        stdout: result.stdout,
        exit_code: result.exit_code,
        ..LayerResponse::default()
    })
}

fn describe() -> Result<(), String> {
    let root = git::FEATURE.describe();
    let mut description = LayerDescription::new(
        git::FEATURE.name(),
        env!("CARGO_PKG_VERSION"),
        git::FEATURE.summary(),
    );
    description.usage = root.usage;
    description.commands = git::commands();
    write_layer_description(&description)
}
