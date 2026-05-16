//! Asserts the bug's surface behavior.  These tests are the
//! authoritative reproducer; the binary in `src/main.rs` is just a
//! human-readable demo.

use stalwart_spam_filter_toml_bug::{parse_with_toml_edit, parse_with_toml_parser};

const BROKEN: &str = include_str!("../fixtures/broken.toml");
const FIXED: &str = include_str!("../fixtures/fixed.toml");

#[test]
fn broken_syntax_is_rejected_by_toml_edit() {
  let result = parse_with_toml_edit(BROKEN);
  assert!(
    result.is_err(),
    "Expected the curly-brace inline-set syntax to be a parse error, \
     but toml_edit accepted it: {:?}",
    result
  );
}

#[test]
fn broken_syntax_emits_errors_to_toml_parser_sink() {
  let errors = parse_with_toml_parser(BROKEN);
  assert!(
    !errors.is_empty(),
    "Expected toml_parser's ErrorSink to receive at least one diagnostic \
     for the curly-brace inline-set syntax, got none"
  );
}

#[test]
fn fixed_syntax_parses_without_error() {
  let result = parse_with_toml_edit(FIXED);
  assert!(
    result.is_ok(),
    "Fixed array syntax should parse cleanly, got: {:?}",
    result
  );
  let doc = result.expect("fixed.toml parses");
  let arr = doc["lookup"]["surbl-hashbl"].as_array().expect("array");
  assert_eq!(arr.len(), 3, "fixed fixture should contain three entries");
}

#[test]
fn fixed_syntax_emits_no_errors_to_toml_parser_sink() {
  let errors = parse_with_toml_parser(FIXED);
  assert!(
    errors.is_empty(),
    "Fixed array syntax should parse without diagnostics, got: {:?}",
    errors
  );
}

/// Investigates whether toml_parser's error recovery still yields data
/// from the section that follows the malformed entry.  The result
/// dictates how much value is silently lost in Stalwart's case.
#[test]
fn data_after_broken_section_is_inspectable() {
  let result = parse_with_toml_edit(BROKEN);
  // We don't assert success/failure here — we just inspect what (if
  // anything) of `[after-broken]` survives the parse, and emit a
  // diagnostic so the reader can see the recovery behavior.
  println!("Parse result of broken fixture: {result:?}");
}
