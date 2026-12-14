const RUST: &str = include_str!("logos/rust.txt");
const PYTHON: &str = include_str!("logos/python.txt");
const JAVASCRIPT: &str = include_str!("logos/javascript.txt");
const TYPESCRIPT: &str = include_str!("logos/typescript.txt");
const GO: &str = include_str!("logos/go.txt");
const C: &str = include_str!("logos/c.txt");
const CPP: &str = include_str!("logos/cpp.txt");
const CSHARP: &str = include_str!("logos/csharp.txt");
const JAVA: &str = include_str!("logos/java.txt");
const KOTLIN: &str = include_str!("logos/kotlin.txt");
const SWIFT: &str = include_str!("logos/swift.txt");
const RUBY: &str = include_str!("logos/ruby.txt");
const PHP: &str = include_str!("logos/php.txt");
const SHELL: &str = include_str!("logos/shell.txt");
const HTML: &str = include_str!("logos/html.txt");
const CSS: &str = include_str!("logos/css.txt");
const LUA: &str = include_str!("logos/lua.txt");
const HASKELL: &str = include_str!("logos/haskell.txt");
const ZIG: &str = include_str!("logos/zig.txt");
const ELIXIR: &str = include_str!("logos/elixir.txt");
const DART: &str = include_str!("logos/dart.txt");
const R: &str = include_str!("logos/r.txt");
const SCALA: &str = include_str!("logos/scala.txt");
const FALLBACK: &str = include_str!("logos/fallback.txt");

#[cfg(test)]
const ALL: &[&str] = &[
    RUST, PYTHON, JAVASCRIPT, TYPESCRIPT, GO, C, CPP, CSHARP, JAVA, KOTLIN, SWIFT, RUBY, PHP,
    SHELL, HTML, CSS, LUA, HASKELL, ZIG, ELIXIR, DART, R, SCALA, FALLBACK,
];

pub(super) fn normalize(language: &str) -> String {
    language
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|value| !matches!(value, ' ' | '-' | '_'))
        .collect()
}

pub(super) fn art(language: &str) -> &'static str {
    match normalize(language).as_str() {
        "rust" => RUST,
        "python" | "jupyternotebook" => PYTHON,
        "javascript" | "js" | "vue" | "svelte" | "astro" | "node" | "nodejs" => JAVASCRIPT,
        "typescript" | "ts" => TYPESCRIPT,
        "go" | "golang" => GO,
        "c" => C,
        "c++" | "cpp" | "cplusplus" => CPP,
        "c#" | "csharp" | "cs" => CSHARP,
        "java" => JAVA,
        "kotlin" | "kt" => KOTLIN,
        "swift" => SWIFT,
        "ruby" | "rb" => RUBY,
        "php" => PHP,
        "shell" | "bash" | "zsh" | "fish" | "sh" | "powershell" | "batchfile" | "nushell" => SHELL,
        "html" => HTML,
        "css" | "scss" | "sass" | "less" | "stylus" => CSS,
        "lua" => LUA,
        "haskell" => HASKELL,
        "zig" => ZIG,
        "elixir" => ELIXIR,
        "dart" => DART,
        "r" => R,
        "scala" => SCALA,
        _ => FALLBACK,
    }
}

pub(super) fn glyph(language: &str) -> Option<&'static str> {
    Some(match normalize(language).as_str() {
        "rust" => "\u{e7a8}",
        "python" | "jupyternotebook" => "\u{e73c}",
        "javascript" | "js" | "vue" | "svelte" | "astro" | "node" | "nodejs" => "\u{e74e}",
        "typescript" | "ts" => "\u{e628}",
        "go" | "golang" => "\u{e724}",
        "c" => "\u{e61e}",
        "c++" | "cpp" | "cplusplus" => "\u{e61d}",
        "c#" | "csharp" | "cs" => "\u{f81a}",
        "java" => "\u{e738}",
        "kotlin" | "kt" => "\u{e634}",
        "swift" => "\u{e755}",
        "ruby" | "rb" => "\u{e739}",
        "php" => "\u{e73d}",
        "shell" | "bash" | "zsh" | "fish" | "sh" | "powershell" | "batchfile" | "nushell" => {
            "\u{f489}"
        }
        "html" => "\u{e736}",
        "css" | "scss" | "sass" | "less" | "stylus" => "\u{e749}",
        "lua" => "\u{e620}",
        "haskell" => "\u{e777}",
        "zig" => "\u{e6a9}",
        "elixir" => "\u{e62d}",
        "dart" => "\u{e798}",
        "scala" => "\u{e737}",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_logo_is_safe_blocks() {
        for art in ALL {
            assert!(!art.trim().is_empty());
            assert!(art.lines().count() <= 12);
            for line in art.lines() {
                assert!(
                    line.chars()
                        .all(|value| matches!(value, ' ' | '█' | '▀' | '▄'))
                );
                assert!(line.chars().count() <= 24);
                assert!(!line.ends_with(' '));
            }
        }
    }

    #[test]
    fn resolves_aliases() {
        assert_eq!(art("Rust"), RUST);
        assert_eq!(art("C++"), CPP);
        assert_eq!(art("cpp"), CPP);
        assert_eq!(art("C#"), CSHARP);
        assert_eq!(art("TypeScript"), TYPESCRIPT);
        assert_eq!(art("Bash"), SHELL);
        assert_eq!(art("SCSS"), CSS);
        assert_eq!(art("Jupyter Notebook"), PYTHON);
        assert_eq!(art("Vue"), JAVASCRIPT);
    }

    #[test]
    fn unknown_uses_fallback() {
        assert_eq!(art("Brainfuck"), FALLBACK);
        assert_eq!(art(""), FALLBACK);
    }

    #[test]
    fn glyphs_for_common_languages() {
        assert_eq!(glyph("Rust"), Some("\u{e7a8}"));
        assert_eq!(glyph("C++"), Some("\u{e61d}"));
        assert_eq!(glyph("unknown"), None);
    }
}
