use std::io::Read;
use std::path::PathBuf;

const SNIFF_BYTES: usize = 8192;

pub(super) fn is_binary(path: &PathBuf, name: &str) -> bool {
    if let Some(extension) = name.rsplit('.').next().map(str::to_ascii_lowercase)
        && matches!(
            extension.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "pdf"
                | "zip"
                | "gz"
                | "xz"
                | "zst"
                | "bz2"
                | "7z"
                | "exe"
                | "dll"
                | "so"
                | "dylib"
                | "wasm"
                | "class"
                | "jar"
                | "ico"
                | "woff"
                | "woff2"
                | "ttf"
                | "otf"
                | "mp3"
                | "mp4"
                | "mov"
                | "webm"
        )
    {
        return true;
    }
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buffer = [0u8; SNIFF_BYTES];
    let Ok(read) = file.read(&mut buffer) else {
        return false;
    };
    buffer[..read].contains(&0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_binary_extensions_without_reading() {
        assert!(is_binary(
            &PathBuf::from("/definitely/missing.png"),
            "logo.png"
        ));
        assert!(!is_binary(
            &PathBuf::from("/definitely/missing.rs"),
            "main.rs"
        ));
    }
}
