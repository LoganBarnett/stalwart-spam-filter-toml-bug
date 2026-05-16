//! CLI that runs both parser layers on the broken and fixed fixtures and
//! prints what each one does.  Useful as a manual demonstration; the
//! authoritative behavior lives in the integration tests.

use stalwart_spam_filter_toml_bug::{parse_with_toml_edit, parse_with_toml_parser};

const BROKEN: &str = include_str!("../fixtures/broken.toml");
const FIXED: &str = include_str!("../fixtures/fixed.toml");

fn dump(label: &str, input: &str) {
  println!("================= {label} =================");
  println!("--- toml_edit ---");
  match parse_with_toml_edit(input) {
    Ok(doc) => println!("OK\n{doc}"),
    Err(e) => println!("ERR: {e}"),
  }
  println!("--- toml_parser errors ---");
  let errors = parse_with_toml_parser(input);
  if errors.is_empty() {
    println!("(none)");
  } else {
    for e in &errors {
      println!("- {e}");
    }
  }
  println!();
}

fn main() {
  dump("BROKEN", BROKEN);
  dump("FIXED", FIXED);
}
