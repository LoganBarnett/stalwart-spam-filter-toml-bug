//! Helpers that exercise both the low-level `toml_parser` events and the
//! higher-level `toml_edit` document API, so test cases can assert on
//! either layer.

use toml_edit::DocumentMut;

/// Returns the result of parsing `input` through `toml_edit`, which uses
/// `toml_parser` internally with the default error-recovery policy.
///
/// `Ok` carries the resulting document; `Err` carries the formatted
/// error string.  The document handle is what real consumers
/// (including Stalwart) ultimately work with.
pub fn parse_with_toml_edit(input: &str) -> Result<DocumentMut, String> {
  input.parse::<DocumentMut>().map_err(|e| e.to_string())
}

/// Returns every diagnostic that `toml_parser`'s `ErrorSink` receives
/// for `input`, formatted via `Debug`.  Empty list ⇒ the parser had
/// nothing to complain about.
pub fn parse_with_toml_parser(input: &str) -> Vec<String> {
  use toml_parser::Source;
  use toml_parser::parser::Event;
  use toml_parser::parser::parse_document;

  let source = Source::new(input);
  let tokens: Vec<_> = source.lex().collect();

  let mut errors: Vec<String> = Vec::new();
  let mut drop_events = |_: Event| {};
  let mut collect_errors = |e: toml_parser::ParseError| {
    errors.push(format!("{:?}", e));
  };
  parse_document(&tokens, &mut drop_events, &mut collect_errors);
  errors
}
