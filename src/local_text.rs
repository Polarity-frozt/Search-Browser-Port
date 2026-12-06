//! Port of `LocalText.swift`: a file on this PC that reads as text,
//! whatever its name says. Only a regular file, only up to a few megabytes,
//! and only when it is UTF-8 with no NUL in it.

/// The most that is read.
pub const LARGEST: u64 = 5 << 20;

/// The file's bytes when it reads as text, else None.
pub fn contents(path: &std::path::Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > LARGEST {
        return None;
    }
    let data = std::fs::read(path).ok()?;
    if is_text(&data) {
        Some(data)
    } else {
        None
    }
}

pub fn is_text(data: &[u8]) -> bool {
    if data.contains(&0) {
        return false;
    }
    std::str::from_utf8(data).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_without_nul_is_text() {
        assert!(is_text("hello".as_bytes()));
        assert!(is_text("héllo".as_bytes()));
        assert!(!is_text(b"hello\0world"));
        assert!(!is_text(&[0xff, 0xfe, 0x00]));
    }

    #[test]
    fn reads_regular_text_files_and_refuses_others() {
        let dir = std::env::temp_dir().join("search-rs-localtext");
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.join("note.txt");
        std::fs::write(&text, "plain words").unwrap();
        assert_eq!(contents(&text), Some(b"plain words".to_vec()));
        let bin = dir.join("blob.bin");
        std::fs::write(&bin, [0u8, 1, 2]).unwrap();
        assert_eq!(contents(&bin), None);
        assert_eq!(contents(&dir), None);
        assert_eq!(contents(&dir.join("missing")), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
