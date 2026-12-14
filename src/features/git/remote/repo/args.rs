use super::HELP;

pub(super) struct Invocation {
    pub json: bool,
    pub source: String,
}

pub(super) enum Options {
    Run(Invocation),
    Help,
}

pub(super) fn parse(args: &[String]) -> Result<Options, String> {
    let mut json = false;
    let mut source = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            "-h" | "--help" => return Ok(Options::Help),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{HELP}"));
            }
            value => {
                if source.is_some() {
                    return Err(format!("expected a single repository\n\n{HELP}"));
                }
                source = Some(value.to_string());
            }
        }
    }
    let Some(source) = source else {
        return Err(format!("missing repository\n\n{HELP}"));
    };
    Ok(Options::Run(Invocation { json, source }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_source_and_json() {
        let Options::Run(invocation) = parse(&args(&["--json", "rust-lang/rust"])).unwrap() else {
            panic!("expected a run invocation");
        };
        assert!(invocation.json);
        assert_eq!(invocation.source, "rust-lang/rust");
    }

    #[test]
    fn parses_source_without_json() {
        let Options::Run(invocation) = parse(&args(&["rust-lang/rust"])).unwrap() else {
            panic!("expected a run invocation");
        };
        assert!(!invocation.json);
        assert_eq!(invocation.source, "rust-lang/rust");
    }

    #[test]
    fn recognizes_help() {
        assert!(matches!(parse(&args(&["-h"])).unwrap(), Options::Help));
        assert!(matches!(parse(&args(&["--help"])).unwrap(), Options::Help));
    }

    #[test]
    fn rejects_missing_extra_and_unknown() {
        assert!(parse(&args(&[])).is_err());
        assert!(parse(&args(&["a/b", "c/d"])).is_err());
        assert!(parse(&args(&["--bogus"])).is_err());
    }
}
