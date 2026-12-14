use super::HELP;
use super::config::Flags;

pub(super) struct Invocation {
    pub json: bool,
    pub source: String,
    pub flags: Flags,
}

pub(super) enum Options {
    Run(Invocation),
    Help,
}

pub(super) fn parse(args: &[String]) -> Result<Options, String> {
    let mut json = false;
    let mut source = None;
    let mut flags = Flags::default();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => json = true,
            "-h" | "--help" => return Ok(Options::Help),
            "--logo" => flags.logo = Some(true),
            "--no-logo" => flags.logo = Some(false),
            "--glyphs" => flags.glyphs = Some(true),
            "--no-glyphs" => flags.glyphs = Some(false),
            "--gap" => flags.gap = Some(next_number(args, &mut index, "--gap")?),
            "--width" => flags.width = Some(next_number(args, &mut index, "--width")?),
            value if value.starts_with("--gap=") => {
                flags.gap = Some(parse_number(
                    value.strip_prefix("--gap=").unwrap_or_default(),
                    "--gap",
                )?);
            }
            value if value.starts_with("--width=") => {
                flags.width = Some(parse_number(
                    value.strip_prefix("--width=").unwrap_or_default(),
                    "--width",
                )?);
            }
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
        index += 1;
    }
    let Some(source) = source else {
        return Err(format!("missing repository\n\n{HELP}"));
    };
    Ok(Options::Run(Invocation {
        json,
        source,
        flags,
    }))
}

fn next_number(args: &[String], index: &mut usize, flag: &str) -> Result<usize, String> {
    *index += 1;
    let Some(value) = args.get(*index) else {
        return Err(format!("missing value for {flag}\n\n{HELP}"));
    };
    parse_number(value, flag)
}

fn parse_number(value: &str, flag: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid value for {flag}: '{value}'\n\n{HELP}"))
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
        assert_eq!(invocation.flags, Flags::default());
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
    fn parses_layout_flags() {
        let Options::Run(invocation) = parse(&args(&[
            "--no-logo",
            "--glyphs",
            "--gap",
            "4",
            "--width=120",
            "rust-lang/rust",
        ]))
        .unwrap() else {
            panic!("expected a run invocation");
        };
        assert_eq!(invocation.flags.logo, Some(false));
        assert_eq!(invocation.flags.glyphs, Some(true));
        assert_eq!(invocation.flags.gap, Some(4));
        assert_eq!(invocation.flags.width, Some(120));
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

    #[test]
    fn rejects_missing_or_invalid_numbers() {
        assert!(parse(&args(&["--gap"])).is_err());
        assert!(parse(&args(&["--gap", "wide"])).is_err());
        assert!(parse(&args(&["--width="])).is_err());
    }
}
