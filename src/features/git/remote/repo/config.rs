const DEFAULT_GAP: usize = 12;
const DEFAULT_WIDTH: usize = 80;
const MIN_WIDTH: usize = 40;
const MAX_WIDTH: usize = 400;
const MAX_GAP: usize = 40;

const LOGO_ENV: &str = "XFETCH_GIT_LOGO";
const GLYPHS_ENV: &str = "XFETCH_GIT_GLYPHS";
const GAP_ENV: &str = "XFETCH_GIT_GAP";
const WIDTH_ENV: &str = "XFETCH_GIT_WIDTH";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Flags {
    pub logo: Option<bool>,
    pub glyphs: Option<bool>,
    pub gap: Option<usize>,
    pub width: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Options {
    pub logo: bool,
    pub glyphs: bool,
    pub gap: usize,
    pub width: usize,
}

impl Options {
    pub(super) fn from_env(flags: Flags) -> Self {
        build(
            flags,
            env_bool(LOGO_ENV),
            env_bool(GLYPHS_ENV),
            env_usize(GAP_ENV),
            env_usize(WIDTH_ENV),
            std::env::var("COLUMNS")
                .ok()
                .as_deref()
                .and_then(number_value),
        )
    }
}

fn build(
    flags: Flags,
    env_logo: Option<bool>,
    env_glyphs: Option<bool>,
    env_gap: Option<usize>,
    env_width: Option<usize>,
    columns: Option<usize>,
) -> Options {
    Options {
        logo: flags.logo.or(env_logo).unwrap_or(true),
        glyphs: flags.glyphs.or(env_glyphs).unwrap_or(false),
        gap: flags.gap.or(env_gap).unwrap_or(DEFAULT_GAP).min(MAX_GAP),
        width: flags
            .width
            .or(env_width)
            .or(columns)
            .unwrap_or(DEFAULT_WIDTH)
            .clamp(MIN_WIDTH, MAX_WIDTH),
    }
}

fn env_bool(name: &str) -> Option<bool> {
    std::env::var(name).ok().as_deref().and_then(bool_value)
}

fn env_usize(name: &str) -> Option<usize> {
    std::env::var(name).ok().as_deref().and_then(number_value)
}

fn bool_value(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "on" | "yes" => Some(true),
        "0" | "false" | "off" | "no" => Some(false),
        _ => None,
    }
}

fn number_value(value: &str) -> Option<usize> {
    value.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(
        logo: Option<bool>,
        glyphs: Option<bool>,
        gap: Option<usize>,
        width: Option<usize>,
    ) -> Flags {
        Flags {
            logo,
            glyphs,
            gap,
            width,
        }
    }

    #[test]
    fn defaults_keep_logo_and_disable_glyphs() {
        let options = build(flags(None, None, None, None), None, None, None, None, None);
        assert_eq!(
            options,
            Options {
                logo: true,
                glyphs: false,
                gap: DEFAULT_GAP,
                width: DEFAULT_WIDTH,
            }
        );
    }

    #[test]
    fn flags_override_environment_and_columns() {
        let options = build(
            flags(Some(false), Some(true), Some(4), Some(120)),
            Some(true),
            Some(false),
            Some(8),
            Some(200),
            Some(60),
        );
        assert_eq!(
            options,
            Options {
                logo: false,
                glyphs: true,
                gap: 4,
                width: 120,
            }
        );
    }

    #[test]
    fn environment_and_columns_are_used_without_flags() {
        let options = build(
            flags(None, None, None, None),
            Some(false),
            Some(true),
            Some(6),
            None,
            Some(90),
        );
        assert!(!options.logo);
        assert!(options.glyphs);
        assert_eq!(options.gap, 6);
        assert_eq!(options.width, 90);
    }

    #[test]
    fn values_are_clamped() {
        let options = build(
            flags(None, None, Some(999), Some(999)),
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(options.gap, MAX_GAP);
        assert_eq!(options.width, MAX_WIDTH);

        let options = build(
            flags(None, None, None, Some(1)),
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(options.width, MIN_WIDTH);
    }

    #[test]
    fn parses_bool_and_number_values() {
        assert_eq!(bool_value("on"), Some(true));
        assert_eq!(bool_value("OFF"), Some(false));
        assert_eq!(bool_value("maybe"), None);
        assert_eq!(number_value(" 42 "), Some(42));
        assert_eq!(number_value("wide"), None);
    }
}
