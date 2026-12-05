//! File naming helpers shared by the organizer.
//!
//! These follow the Readarr naming rules the C# fork relies on:
//! `{{` and `}}` emit literal braces, single-brace tokens are replaced
//! case-insensitively, and a path component is limited to 255 UTF-8 bytes.

/// Maximum length of a single file-name component on common filesystems.
pub const MAX_FILENAME_BYTES: usize = 255;

/// Render a naming pattern with the supplied tokens.
///
/// Token names are matched case-insensitively. Unknown tokens render as an
/// empty string. `{{` and `}}` render as literal `{` and `}` and are never
/// treated as token delimiters.
pub fn render(pattern: &str, tokens: &[(&str, &str)]) -> String {
    let mut output = String::with_capacity(pattern.len());
    let mut chars = pattern.char_indices().peekable();

    while let Some((_, ch)) = chars.next() {
        match ch {
            '{' if matches!(chars.peek(), Some((_, '{'))) => {
                chars.next();
                output.push('{');
            }
            '}' if matches!(chars.peek(), Some((_, '}'))) => {
                chars.next();
                output.push('}');
            }
            '{' => {
                let mut name = String::new();
                let mut closed = false;

                for (_, inner) in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }

                    name.push(inner);
                }

                if closed {
                    output.push_str(lookup(&name, tokens));
                } else {
                    output.push('{');
                    output.push_str(&name);
                }
            }
            other => output.push(other),
        }
    }

    output
}

fn lookup<'a>(name: &str, tokens: &[(&str, &'a str)]) -> &'a str {
    tokens
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name.trim()))
        .map(|(_, value)| *value)
        .unwrap_or("")
}

/// Truncate a value so that its UTF-8 encoding fits in `max_bytes`.
///
/// The cut always lands on a character boundary.
pub fn truncate(value: &str, max_bytes: usize) -> &str {
    if value.len() <= max_bytes {
        return value;
    }

    let mut end = max_bytes;

    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }

    &value[..end]
}

/// Format the leading integer of a free-text series position.
///
/// Positions such as `2.5`, `2, Part 1` or `1-3` keep their remainder; only the
/// leading number is padded. A format consisting of zeroes (`00`, `000`) sets the
/// minimum width, matching `{Book SeriesPosition:00}`. Other formats and
/// non-numeric positions are returned unchanged.
pub fn format_series_position(position: &str, format: &str) -> String {
    if position.trim().is_empty() || format.is_empty() {
        return position.to_string();
    }

    let start = position.trim_start();
    let digits = start
        .char_indices()
        .take_while(|(_, ch)| ch.is_ascii_digit())
        .count();

    if digits == 0 {
        return position.to_string();
    }

    let Ok(number) = start[..digits].parse::<u64>() else {
        return position.to_string();
    };

    if !format.chars().all(|ch| ch == '0') {
        return position.to_string();
    }

    format!("{number:0width$}{}", &start[digits..], width = format.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKENS: &[(&str, &str)] = &[
        ("Book Title", "Hybrid Theory"),
        ("Author Name", "Linkin Park"),
    ];

    #[test]
    fn replaces_tokens_case_insensitively() {
        assert_eq!(
            render("Linkin Park - {book title}", TOKENS),
            "Linkin Park - Hybrid Theory"
        );
    }

    #[test]
    fn escapes_literal_braces() {
        assert_eq!(
            render("Some Escaped {{ Book", TOKENS),
            "Some Escaped { Book"
        );
        assert_eq!(
            render("Some Escaped }} Book", TOKENS),
            "Some Escaped } Book"
        );
        assert_eq!(render("{{Book Title}}", TOKENS), "{Book Title}");
        assert_eq!(render("{{{Book Title}}}", TOKENS), "{Hybrid Theory}");
    }

    #[test]
    fn leaves_an_unclosed_token_alone() {
        assert_eq!(render("Book {Title", TOKENS), "Book {Title");
    }

    #[test]
    fn truncates_to_a_character_boundary() {
        assert_eq!(truncate("abcdef", 4), "abcd");
        assert_eq!(truncate("aébc", 2), "a");
        assert_eq!(truncate("aébc", 3), "aé");
        assert_eq!(truncate("aébc", 4), "aéb");
        assert_eq!(truncate("aébc", 5), "aébc");
    }

    #[test]
    fn formats_series_position_leading_integer() {
        assert_eq!(format_series_position("1", "00"), "01");
        assert_eq!(format_series_position("10", "00"), "10");
        assert_eq!(format_series_position("3", "000"), "003");
        assert_eq!(format_series_position("2.5", "00"), "02.5");
        assert_eq!(format_series_position("2, Part 1", "00"), "02, Part 1");
        assert_eq!(format_series_position("1-3", "00"), "01-3");
    }

    #[test]
    fn leaves_non_numeric_series_positions_alone() {
        assert_eq!(format_series_position("Prequel", "00"), "Prequel");
        assert_eq!(format_series_position("3", "D3"), "3");
    }

    #[test]
    fn filename_limit_is_255_bytes() {
        let value = "é".repeat(200);

        assert_eq!(truncate(&value, MAX_FILENAME_BYTES).len(), 254);
    }
}
