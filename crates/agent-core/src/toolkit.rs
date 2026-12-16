//! What the Android toolkit (`android.rs`) uses: output cut to a size, and a path a call
//! gives, full or from the person's home.

use std::path::{Path, PathBuf};

/// A text cut at `most` characters, its newest kept when `tail`.
pub fn cut(text: &str, most: usize, tail: bool) -> String {
    let n = text.chars().count();
    if n <= most {
        return text.to_string();
    }
    if tail {
        let kept: String = text.chars().skip(n - most).collect();
        format!("…[{} characters before cut]\n{kept}", n - most)
    } else {
        format!("{}\n…[cut at {most} characters]", text.chars().take(most).collect::<String>())
    }
}

/// A path a call gives: full, or relative to the person's home.
pub fn path_of(home: &Path, given: &str) -> Result<PathBuf, String> {
    let given = given.trim();
    if given.is_empty() {
        return Err("Give the 'path'.".into());
    }
    let p = Path::new(given);
    Ok(if p.is_absolute() { p.to_path_buf() } else { home.join(p) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_cut_from_the_end_or_the_start() {
        assert_eq!(cut("abc", 5, false), "abc");
        assert_eq!(cut("abcdef", 3, false), "abc\n…[cut at 3 characters]");
        assert_eq!(cut("abcdef", 3, true), "…[3 characters before cut]\ndef");
        let home = Path::new("/home/me");
        assert_eq!(path_of(home, " notes.txt ").unwrap(), home.join("notes.txt"));
        assert!(path_of(home, "").is_err());
        let full = std::env::temp_dir();
        assert_eq!(path_of(home, full.to_str().unwrap()).unwrap(), full);
    }
}
