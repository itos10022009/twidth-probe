use twidth::error::ProbeError;
use twidth::wrap::{wrap_line, wrap_text};
use twidth::{parse_positive, resolve_width};

#[test]
fn wraps_at_word_boundaries() {
    let lines = wrap_line("alpha beta gamma", 10).unwrap();
    assert_eq!(lines, vec!["alpha beta", "gamma"]);
}

#[test]
fn splits_long_words() {
    let lines = wrap_line("abcdefgh", 3).unwrap();
    assert_eq!(lines, vec!["abc", "def", "gh"]);
}

#[test]
fn preserves_blank_lines() {
    let lines = wrap_text("one two\n\nthree", 7).unwrap();
    assert_eq!(lines, vec!["one two", "", "three"]);
}

#[test]
fn rejects_zero_width() {
    let err = wrap_line("text", 0).unwrap_err();
    assert!(matches!(err, ProbeError::WidthUnavailable));
}

#[test]
fn parses_positive_values() {
    assert_eq!(parse_positive("42", "--width").unwrap(), 42);
    let err = parse_positive("0", "--width").unwrap_err();
    assert!(matches!(
        err,
        ProbeError::InvalidNumber {
            flag: "--width",
            ..
        }
    ));
}

#[test]
fn explicit_width_beats_fallback() {
    assert_eq!(resolve_width(Some(33), 80).unwrap(), 33);
}

#[test]
fn wraps_empty_input() {
    assert_eq!(wrap_text("", 20).unwrap(), Vec::<String>::new());
}

#[test]
fn splits_then_joins_tail() {
    let lines = wrap_line("abcdefg hi", 4).unwrap();
    assert_eq!(lines, vec!["abcd", "efg", "hi"]);
}
