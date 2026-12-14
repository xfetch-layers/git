use serde_json::Value;
use unicode_width::UnicodeWidthChar;

use super::config::Options;
use super::logo;

const GAP: usize = 2;
const ELLIPSIS: &str = "...";
const MIN_INFO_WIDTH: usize = 12;

const GLYPH_REPO: &str = "\u{f09b}";
const GLYPH_AUTHOR: &str = "\u{f007}";
const GLYPH_CODE: &str = "\u{f121}";
const GLYPH_STARS: &str = "\u{f005}";
const GLYPH_FORKS: &str = "\u{f126}";
const GLYPH_WATCHERS: &str = "\u{f06e}";
const GLYPH_ISSUES: &str = "\u{f188}";
const GLYPH_LICENSE: &str = "\u{f0fc}";
const GLYPH_UPDATED: &str = "\u{f017}";
const GLYPH_URL: &str = "\u{f0c1}";
const GLYPH_DESCRIPTION: &str = "\u{f05a}";

pub(super) fn text(model: &Value, options: &Options) -> String {
    let info = info_lines(model, options.glyphs);
    if !options.logo {
        return info
            .into_iter()
            .map(|line| truncate(&line, options.width))
            .collect::<Vec<_>>()
            .join("\n");
    }

    let primary = primary_language(model);
    let art = logo::art(primary.unwrap_or(""));
    let logo_lines = art.lines().collect::<Vec<_>>();
    let logo_width = logo_lines
        .iter()
        .map(|line| display_width(line))
        .max()
        .unwrap_or(0);
    let mut gap = options.gap + GAP;
    let mut info_width = options.width.saturating_sub(logo_width + gap);
    if info_width < MIN_INFO_WIDTH {
        gap = GAP;
        info_width = options
            .width
            .saturating_sub(logo_width + gap)
            .max(MIN_INFO_WIDTH);
    }
    let height = logo_lines.len().max(info.len());
    let mut lines = Vec::with_capacity(height);

    for index in 0..height {
        let left = logo_lines.get(index).copied().unwrap_or("");
        let right = info
            .get(index)
            .map(|line| truncate(line, info_width))
            .unwrap_or_default();
        let mut line = String::new();
        line.push_str(left);
        line.push_str(&" ".repeat(logo_width.saturating_sub(display_width(left))));
        line.push_str(&" ".repeat(gap));
        line.push_str(&right);
        lines.push(line.trim_end().to_string());
    }

    lines.join("\n")
}

fn info_lines(model: &Value, glyphs: bool) -> Vec<String> {
    let primary = primary_language(model);
    let entries = [
        ("repo", field(model, "repo"), GLYPH_REPO),
        ("author", field(model, "author"), GLYPH_AUTHOR),
        (
            "languages",
            language_list(model),
            primary.and_then(logo::glyph).unwrap_or(GLYPH_CODE),
        ),
        ("stars", field(model, "stars"), GLYPH_STARS),
        ("forks", field(model, "forks"), GLYPH_FORKS),
        ("watchers", field(model, "watchers"), GLYPH_WATCHERS),
        ("open issues", field(model, "open_issues"), GLYPH_ISSUES),
        ("license", field(model, "license"), GLYPH_LICENSE),
        ("updated", field(model, "updated"), GLYPH_UPDATED),
        ("url", field(model, "url"), GLYPH_URL),
        (
            "description",
            field(model, "description"),
            GLYPH_DESCRIPTION,
        ),
    ];

    entries
        .into_iter()
        .map(|(key, value, glyph)| {
            let line = format!("{key}: {value}");
            if glyphs {
                format!("{glyph} {line}")
            } else {
                line
            }
        })
        .collect()
}

fn primary_language(model: &Value) -> Option<&str> {
    model["languages"]
        .as_array()?
        .iter()
        .find_map(Value::as_str)
}

fn language_list(model: &Value) -> String {
    model["languages"]
        .as_array()
        .map(|entries| {
            entries
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "none".to_string())
}

fn field(model: &Value, key: &str) -> String {
    match &model[key] {
        Value::String(value) => value.clone(),
        Value::Null => "none".to_string(),
        value => value.to_string(),
    }
}

fn truncate(value: &str, max: usize) -> String {
    if display_width(value) <= max {
        return value.to_string();
    }
    let budget = max.saturating_sub(ELLIPSIS.len());
    let mut result = String::new();
    let mut used = 0;
    for character in value.chars() {
        let width = character_width(character);
        if used + width > budget {
            break;
        }
        result.push(character);
        used += width;
    }
    result.push_str(ELLIPSIS);
    result
}

fn display_width(value: &str) -> usize {
    value.chars().map(character_width).sum()
}

fn character_width(value: char) -> usize {
    UnicodeWidthChar::width(value).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn model() -> Value {
        json!({
            "repo": "rust-lang/rust",
            "author": "rust-lang",
            "languages": ["Rust", "Shell"],
            "stars": 100,
            "forks": 20,
            "watchers": 5,
            "open_issues": 7,
            "license": "MIT",
            "updated": "2026-12-01T00:00:00Z",
            "url": "https://github.com/rust-lang/rust",
            "description": "A language",
        })
    }

    fn options(logo: bool, glyphs: bool, gap: usize, width: usize) -> Options {
        Options {
            logo,
            glyphs,
            gap,
            width,
        }
    }

    #[test]
    fn renders_all_fields() {
        let text = text(&model(), &options(false, false, 12, 200));
        assert!(text.contains("repo: rust-lang/rust"));
        assert!(text.contains("languages: Rust, Shell"));
        assert!(text.contains("open issues: 7"));
        assert!(text.contains("description: A language"));
    }

    #[test]
    fn renders_logo_side_by_side() {
        let text = text(&model(), &options(true, false, 12, 200));
        let lines = text.lines().collect::<Vec<_>>();
        assert!(lines[0].contains("repo: rust-lang/rust"));
        assert!(lines[0].contains('█') || lines[0].contains('▀') || lines[0].contains('▄'));
        assert!(lines[3].contains("stars: 100"));
    }

    #[test]
    fn renders_without_logo() {
        let text = text(&model(), &options(false, false, 12, 200));
        assert!(!text.contains("RUST"));
        assert!(text.starts_with("repo: rust-lang/rust"));
    }

    #[test]
    fn renders_glyphs_when_enabled() {
        let text = text(&model(), &options(false, true, 12, 200));
        assert!(text.contains("\u{f09b} repo: rust-lang/rust"));
        assert!(text.contains("\u{e7a8} languages: Rust, Shell"));
    }

    #[test]
    fn truncates_to_the_width_budget() {
        let model = json!({
            "repo": "rust-lang/rust",
            "languages": ["Rust"],
            "description": "A very long description that cannot fit in a narrow terminal at all",
        });
        let text = text(&model, &options(false, false, 12, 40));
        assert!(text.contains("..."));
        assert!(text.lines().all(|line| display_width(line) <= 40));
    }

    #[test]
    fn narrow_layout_reduces_the_gap() {
        let text = text(&model(), &options(true, false, 12, 40));
        assert!(text.lines().all(|line| display_width(line) <= 40));
    }

    #[test]
    fn renders_empty_languages_as_none() {
        let model = json!({ "languages": [], "repo": "a/b" });
        assert!(text(&model, &options(false, false, 12, 200)).contains("languages: none"));
    }

    #[test]
    fn uses_fallback_logo_without_languages() {
        let model = json!({ "languages": [], "repo": "a/b" });
        let text = text(&model, &options(true, false, 12, 200));
        assert!(text.contains("repo: a/b"));
        assert!(text.contains('█') || text.contains('▀') || text.contains('▄'));
    }
}
