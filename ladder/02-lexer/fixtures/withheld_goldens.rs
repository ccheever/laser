// Generated from fixtures/withheld/*.jsonl by the maintainers.
use exact_lexer::{tokenize_all, Token, TokenKind, LexError};

#[test]
fn withheld_c14_bracket_ignores_indent() {
  let expected = vec![Token { kind: TokenKind::Ident("component".into()), line: 1, col: 1, end_col: 10 }, Token { kind: TokenKind::Ident("A".into()), line: 1, col: 11, end_col: 12 }, Token { kind: TokenKind::Newline, line: 1, col: 12, end_col: 12 }, Token { kind: TokenKind::Indent, line: 2, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("x".into()), line: 2, col: 3, end_col: 4 }, Token { kind: TokenKind::Punct("=".into()), line: 2, col: 5, end_col: 6 }, Token { kind: TokenKind::Punct("(".into()), line: 2, col: 7, end_col: 8 }, Token { kind: TokenKind::Number(1.0), line: 2, col: 8, end_col: 9 }, Token { kind: TokenKind::Punct("+".into()), line: 2, col: 10, end_col: 11 }, Token { kind: TokenKind::Number(2.0), line: 3, col: 1, end_col: 2 }, Token { kind: TokenKind::Punct(")".into()), line: 3, col: 2, end_col: 3 }, Token { kind: TokenKind::Newline, line: 3, col: 3, end_col: 3 }, Token { kind: TokenKind::Ident("y".into()), line: 4, col: 3, end_col: 4 }, Token { kind: TokenKind::Punct("=".into()), line: 4, col: 5, end_col: 6 }, Token { kind: TokenKind::Number(3.0), line: 4, col: 7, end_col: 8 }, Token { kind: TokenKind::Newline, line: 4, col: 8, end_col: 8 }, Token { kind: TokenKind::Dedent, line: 5, col: 1, end_col: 1 }, Token { kind: TokenKind::Eof, line: 5, col: 1, end_col: 1 }];
  assert_eq!(tokenize_all("component A\n  x = (1 +\n2)\n  y = 3\n"), Ok(expected));
}

#[test]
fn withheld_c15_trailing_comments() {
  let expected = vec![Token { kind: TokenKind::Ident("a".into()), line: 1, col: 1, end_col: 2 }, Token { kind: TokenKind::Punct("=".into()), line: 1, col: 3, end_col: 4 }, Token { kind: TokenKind::Str("s".into()), line: 1, col: 5, end_col: 8 }, Token { kind: TokenKind::Newline, line: 1, col: 28, end_col: 28 }, Token { kind: TokenKind::Ident("b".into()), line: 2, col: 1, end_col: 2 }, Token { kind: TokenKind::Punct("=".into()), line: 2, col: 3, end_col: 4 }, Token { kind: TokenKind::Number(2.0), line: 2, col: 5, end_col: 6 }, Token { kind: TokenKind::Newline, line: 2, col: 17, end_col: 17 }, Token { kind: TokenKind::Eof, line: 3, col: 1, end_col: 1 }];
  assert_eq!(tokenize_all("a = \"s\" // trailing comment\nb = 2 // another\n"), Ok(expected));
}

#[test]
fn withheld_c16_comment_between_levels() {
  let expected = vec![Token { kind: TokenKind::Ident("component".into()), line: 1, col: 1, end_col: 10 }, Token { kind: TokenKind::Ident("A".into()), line: 1, col: 11, end_col: 12 }, Token { kind: TokenKind::Newline, line: 1, col: 12, end_col: 12 }, Token { kind: TokenKind::Indent, line: 2, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("child".into()), line: 2, col: 3, end_col: 8 }, Token { kind: TokenKind::Newline, line: 2, col: 8, end_col: 8 }, Token { kind: TokenKind::Indent, line: 3, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("x".into()), line: 3, col: 5, end_col: 6 }, Token { kind: TokenKind::Punct("=".into()), line: 3, col: 7, end_col: 8 }, Token { kind: TokenKind::Number(1.0), line: 3, col: 9, end_col: 10 }, Token { kind: TokenKind::Newline, line: 3, col: 10, end_col: 10 }, Token { kind: TokenKind::Dedent, line: 5, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("y".into()), line: 5, col: 3, end_col: 4 }, Token { kind: TokenKind::Punct("=".into()), line: 5, col: 5, end_col: 6 }, Token { kind: TokenKind::Number(2.0), line: 5, col: 7, end_col: 8 }, Token { kind: TokenKind::Newline, line: 5, col: 8, end_col: 8 }, Token { kind: TokenKind::Dedent, line: 6, col: 1, end_col: 1 }, Token { kind: TokenKind::Eof, line: 6, col: 1, end_col: 1 }];
  assert_eq!(tokenize_all("component A\n  child\n    x = 1\n  // comment at outer level\n  y = 2\n"), Ok(expected));
}

#[test]
fn withheld_c18_leading_indent() {
  let expected = vec![Token { kind: TokenKind::Indent, line: 1, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("leading".into()), line: 1, col: 3, end_col: 10 }, Token { kind: TokenKind::Ident("indent".into()), line: 1, col: 11, end_col: 17 }, Token { kind: TokenKind::Ident("at".into()), line: 1, col: 18, end_col: 20 }, Token { kind: TokenKind::Ident("file".into()), line: 1, col: 21, end_col: 25 }, Token { kind: TokenKind::Ident("start".into()), line: 1, col: 26, end_col: 31 }, Token { kind: TokenKind::Newline, line: 1, col: 31, end_col: 31 }, Token { kind: TokenKind::Dedent, line: 2, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("x".into()), line: 2, col: 1, end_col: 2 }, Token { kind: TokenKind::Punct("=".into()), line: 2, col: 3, end_col: 4 }, Token { kind: TokenKind::Number(1.0), line: 2, col: 5, end_col: 6 }, Token { kind: TokenKind::Newline, line: 2, col: 6, end_col: 6 }, Token { kind: TokenKind::Eof, line: 3, col: 1, end_col: 1 }];
  assert_eq!(tokenize_all("  leading indent at file start\nx = 1\n"), Ok(expected));
}

#[test]
fn withheld_c19_blank_lines() {
  let expected = vec![Token { kind: TokenKind::Ident("a".into()), line: 1, col: 1, end_col: 2 }, Token { kind: TokenKind::Punct("=".into()), line: 1, col: 3, end_col: 4 }, Token { kind: TokenKind::Number(1.0), line: 1, col: 5, end_col: 6 }, Token { kind: TokenKind::Newline, line: 1, col: 6, end_col: 6 }, Token { kind: TokenKind::Ident("b".into()), line: 5, col: 1, end_col: 2 }, Token { kind: TokenKind::Punct("=".into()), line: 5, col: 3, end_col: 4 }, Token { kind: TokenKind::Number(2.0), line: 5, col: 5, end_col: 6 }, Token { kind: TokenKind::Newline, line: 5, col: 6, end_col: 6 }, Token { kind: TokenKind::Eof, line: 6, col: 1, end_col: 1 }];
  assert_eq!(tokenize_all("a = 1\n\n\n\nb = 2\n"), Ok(expected));
}

#[test]
fn withheld_c20_dedent_to_attributes_level() {
  let expected = vec![Token { kind: TokenKind::Ident("component".into()), line: 1, col: 1, end_col: 10 }, Token { kind: TokenKind::Ident("A".into()), line: 1, col: 11, end_col: 12 }, Token { kind: TokenKind::Newline, line: 1, col: 12, end_col: 12 }, Token { kind: TokenKind::Indent, line: 2, col: 1, end_col: 1 }, Token { kind: TokenKind::Ident("x".into()), line: 2, col: 5, end_col: 6 }, Token { kind: TokenKind::Punct("=".into()), line: 2, col: 7, end_col: 8 }, Token { kind: TokenKind::Number(1.0), line: 2, col: 9, end_col: 10 }, Token { kind: TokenKind::Newline, line: 2, col: 10, end_col: 10 }, Token { kind: TokenKind::Ident("y".into()), line: 3, col: 3, end_col: 4 }, Token { kind: TokenKind::Punct("=".into()), line: 3, col: 5, end_col: 6 }, Token { kind: TokenKind::Number(2.0), line: 3, col: 7, end_col: 8 }, Token { kind: TokenKind::Newline, line: 3, col: 8, end_col: 8 }, Token { kind: TokenKind::Dedent, line: 4, col: 1, end_col: 1 }, Token { kind: TokenKind::Eof, line: 4, col: 1, end_col: 1 }];
  assert_eq!(tokenize_all("component A\n    x = 1\n  y = 2\n"), Ok(expected));
}

#[test]
fn withheld_e06_slash_at_end() {
  let expected = vec![LexError { id: "syntax-bad-escape".into(), message: "a `\\` ends the line, escaping nothing; a string accepts \\n \\t \\\" \\\\ \\` \\$".into(), line: 1, col: 5 }];
  assert_eq!(tokenize_all("s = \"ends with slash \\\n"), Err(expected));
}

#[test]
fn withheld_e09_hex_word() {
  let expected = vec![LexError { id: "syntax-unexpected-char".into(), message: "unexpected `#`: a hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment starts with `//`".into(), line: 1, col: 5 }];
  assert_eq!(tokenize_all("c = #1f9d62x\n"), Err(expected));
}

#[test]
fn withheld_e12_refusal_cap() {
  let expected = vec![LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 1, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 8, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 15, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 22, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 29, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 36, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 43, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 50, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 57, col: 5 }];
  assert_eq!(tokenize_all("b = @\na = 1\na = 2\na = 3\na = 4\na = 5\na = 6\nb = @\na = 8\na = 9\na = 10\na = 11\na = 12\na = 13\nb = @\na = 15\na = 16\na = 17\na = 18\na = 19\na = 20\nb = @\na = 22\na = 23\na = 24\na = 25\na = 26\na = 27\nb = @\na = 29\na = 30\na = 31\na = 32\na = 33\na = 34\nb = @\na = 36\na = 37\na = 38\na = 39\na = 40\na = 41\nb = @\na = 43\na = 44\na = 45\na = 46\na = 47\na = 48\nb = @\na = 50\na = 51\na = 52\na = 53\na = 54\na = 55\nb = @\na = 57\na = 58\na = 59\n"), Err(expected));
}
