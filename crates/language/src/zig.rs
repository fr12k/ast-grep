#![cfg(test)]
use super::*;

fn test_match(query: &str, source: &str) {
  use crate::test::test_match_lang;
  test_match_lang(query, source, Zig);
}

fn test_non_match(query: &str, source: &str) {
  use crate::test::test_non_match_lang;
  test_non_match_lang(query, source, Zig);
}

#[test]
fn test_zig_str() {
  test_match("print($A)", "print(123)");
  test_match("print(\"hello\")", "print(\"hello\")");
  test_non_match("print(\"hello\")", "print(\"world\")");
  test_non_match("\"hello\"", "\"world\"");
}

#[test]
fn test_zig_pattern() {
  test_match("var $NAME = $VAL;", "var x = 42;");
}

fn test_replace(src: &str, pattern: &str, replacer: &str) -> String {
  use crate::test::test_replace_lang;
  test_replace_lang(src, pattern, replacer, Zig)
}

#[test]
fn test_zig_replace() {
  let ret = test_replace(
    "const x = 42;",
    "const $NAME = $VAL;",
    "const $NAME: i32 = $VAL;",
  );
  assert_eq!(ret, "const x: i32 = 42;");
}
