//! Path comparison helpers.

use unicode_normalization::UnicodeNormalization;

/// Normalize a path to Unicode NFC so equivalent representations compare equal.
pub fn normalize(path: &str) -> String {
    path.nfc().collect()
}

/// Compare two paths after Unicode normalization.
pub fn paths_equal(first: &str, second: &str) -> bool {
    normalize(first) == normalize(second)
}

#[cfg(test)]
mod tests {
    use unicode_normalization::UnicodeNormalization;

    use super::*;

    #[test]
    fn compares_equivalent_unicode_representations() {
        let composed = "/books/André.epub";
        let decomposed: String = "/books/André.epub".nfd().collect();

        assert_ne!(composed, decomposed);
        assert!(paths_equal(composed, &decomposed));
    }

    #[test]
    fn keeps_distinct_paths_distinct() {
        assert!(!paths_equal("/books/a.epub", "/books/b.epub"));
    }
}
