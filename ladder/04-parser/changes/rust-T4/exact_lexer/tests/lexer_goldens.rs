// Generated from fixtures/public/*.jsonl by the maintainers. Do not edit.
use exact_lexer::{tokenize_all, LexError, Token, TokenKind};

#[test]
fn c01_indent() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("component".into()),
            line: 1,
            col: 1,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("A".into()),
            line: 1,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Indent,
            line: 2,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("width".into()),
            line: 2,
            col: 3,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Number(10.0),
            line: 2,
            col: 11,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 13,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Ident("child".into()),
            line: 4,
            col: 3,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 4,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Indent,
            line: 5,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("x".into()),
            line: 5,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 5,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 5,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 10,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 6,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 6,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Eof,
            line: 6,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("component A\n  width = 10\n  // note\n  child\n    x = 1\n"),
        Ok(expected)
    );
}

#[test]
fn c02_blank_comment_dedent() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("style".into()),
            line: 1,
            col: 1,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Ident("Button".into()),
            line: 1,
            col: 7,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 13,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Indent,
            line: 2,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("color".into()),
            line: 2,
            col: 3,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Str("red".into()),
            line: 2,
            col: 11,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 16,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Ident("size".into()),
            line: 3,
            col: 3,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 3,
            col: 8,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Number(12.5),
            line: 3,
            col: 10,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 14,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Ident("hover".into()),
            line: 6,
            col: 3,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 6,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Indent,
            line: 7,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("color".into()),
            line: 7,
            col: 5,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 7,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Str("#1f9d62".into()),
            line: 7,
            col: 13,
            end_col: 20,
        },
        Token {
            kind: TokenKind::Newline,
            line: 7,
            col: 20,
            end_col: 20,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 8,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("padding".into()),
            line: 8,
            col: 3,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 8,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Number(4.0),
            line: 8,
            col: 13,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Newline,
            line: 8,
            col: 14,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 9,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Eof,
            line: 9,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(tokenize_all("style Button\n  color = \"red\"\n  size = 12.5\n\n  // comment line\n  hover\n    color = #1f9d62\n  padding = 4\n"), Ok(expected));
}

#[test]
fn c03_bracket_multiline() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("fn".into()),
            line: 1,
            col: 1,
            end_col: 3,
        },
        Token {
            kind: TokenKind::Ident("add".into()),
            line: 1,
            col: 4,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Punct("(".into()),
            line: 1,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("a".into()),
            line: 1,
            col: 8,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Punct(",".into()),
            line: 1,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("b".into()),
            line: 1,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Punct(")".into()),
            line: 1,
            col: 12,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 13,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Indent,
            line: 2,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("a".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Punct("+".into()),
            line: 2,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Ident("b".into()),
            line: 2,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 3,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("test".into()),
            line: 3,
            col: 1,
            end_col: 5,
        },
        Token {
            kind: TokenKind::Str("names".into()),
            line: 3,
            col: 6,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 13,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Indent,
            line: 4,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("add".into()),
            line: 4,
            col: 3,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("(".into()),
            line: 4,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 4,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Punct(",".into()),
            line: 4,
            col: 8,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Number(2.0),
            line: 5,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct(")".into()),
            line: 5,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 7,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 6,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Eof,
            line: 6,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("fn add(a, b)\n  a + b\ntest \"names\"\n  add(1,\n    2)\n"),
        Ok(expected)
    );
}

#[test]
fn c04_open_bracket_then_decl() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("component".into()),
            line: 1,
            col: 1,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("A".into()),
            line: 1,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Indent,
            line: 2,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("items".into()),
            line: 2,
            col: 3,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Punct("[".into()),
            line: 2,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 2,
            col: 12,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Punct(",".into()),
            line: 2,
            col: 13,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Number(2.0),
            line: 2,
            col: 15,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Punct(",".into()),
            line: 2,
            col: 16,
            end_col: 17,
        },
        Token {
            kind: TokenKind::Number(3.0),
            line: 3,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("]".into()),
            line: 3,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 7,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Ident("more".into()),
            line: 4,
            col: 3,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 4,
            col: 8,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Ident("f".into()),
            line: 4,
            col: 10,
            end_col: 11,
        },
        Token {
            kind: TokenKind::Punct("(".into()),
            line: 4,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 4,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 5,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("component".into()),
            line: 5,
            col: 1,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("B".into()),
            line: 5,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Indent,
            line: 6,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("x".into()),
            line: 6,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 6,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 6,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 6,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 7,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Eof,
            line: 7,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("component A\n  items = [1, 2,\n    3]\n  more = f(\ncomponent B\n  x = 1\n"),
        Ok(expected)
    );
}

#[test]
fn c05_attributes_only_rule() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("component".into()),
            line: 1,
            col: 1,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("A".into()),
            line: 1,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Indent,
            line: 2,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("child".into()),
            line: 2,
            col: 3,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Indent,
            line: 3,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("aria-label".into()),
            line: 3,
            col: 7,
            end_col: 17,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 3,
            col: 18,
            end_col: 19,
        },
        Token {
            kind: TokenKind::Str("x".into()),
            line: 3,
            col: 20,
            end_col: 23,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 23,
            end_col: 23,
        },
        Token {
            kind: TokenKind::Ident("font-size".into()),
            line: 4,
            col: 7,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 4,
            col: 17,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Number(3.0),
            line: 4,
            col: 19,
            end_col: 20,
        },
        Token {
            kind: TokenKind::Newline,
            line: 4,
            col: 20,
            end_col: 20,
        },
        Token {
            kind: TokenKind::Ident("grand".into()),
            line: 5,
            col: 5,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 10,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Indent,
            line: 6,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("y".into()),
            line: 6,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 6,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 6,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 6,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 7,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 7,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 7,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Eof,
            line: 7,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(tokenize_all("component A\n  child\n      aria-label = \"x\"\n      font-size = 3\n    grand\n      y = 1\n"), Ok(expected));
}

#[test]
fn c06_idents_hyphens_vendor() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("x".into()),
            line: 1,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 1,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Ident("font-size".into()),
            line: 1,
            col: 5,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Punct("-".into()),
            line: 1,
            col: 15,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 1,
            col: 17,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 18,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Ident("y".into()),
            line: 2,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Ident("a".into()),
            line: 2,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("-".into()),
            line: 2,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("b".into()),
            line: 2,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 10,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("z".into()),
            line: 3,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 3,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Ident("x".into()),
            line: 3,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("-".into()),
            line: 3,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 3,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("w".into()),
            line: 4,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 4,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Ident("-webkit-text-stroke".into()),
            line: 4,
            col: 5,
            end_col: 24,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 4,
            col: 25,
            end_col: 26,
        },
        Token {
            kind: TokenKind::Number(2.0),
            line: 4,
            col: 27,
            end_col: 28,
        },
        Token {
            kind: TokenKind::Newline,
            line: 4,
            col: 28,
            end_col: 28,
        },
        Token {
            kind: TokenKind::Ident("v".into()),
            line: 5,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 5,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Punct("-".into()),
            line: 5,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Ident("webkit-x".into()),
            line: 5,
            col: 6,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Punct("+".into()),
            line: 5,
            col: 15,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 5,
            col: 17,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 18,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Eof,
            line: 6,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(tokenize_all("x = font-size - 1\ny = a - b\nz = x-1\nw = -webkit-text-stroke = 2\nv = -webkit-x + 1\n"), Ok(expected));
}

#[test]
fn c07_numbers() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("a".into()),
            line: 1,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 1,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 1,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 6,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Ident("b".into()),
            line: 2,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(2.5),
            line: 2,
            col: 5,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("c".into()),
            line: 3,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 3,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Ident("rows".into()),
            line: 3,
            col: 5,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Punct(".".into()),
            line: 3,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Number(0.0),
            line: 3,
            col: 10,
            end_col: 11,
        },
        Token {
            kind: TokenKind::Punct(".".into()),
            line: 3,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Ident("steps".into()),
            line: 3,
            col: 12,
            end_col: 17,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 17,
            end_col: 17,
        },
        Token {
            kind: TokenKind::Ident("d".into()),
            line: 4,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 4,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(1e300),
            line: 4,
            col: 5,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Newline,
            line: 4,
            col: 10,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("e".into()),
            line: 5,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 5,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(0.0025),
            line: 5,
            col: 5,
            end_col: 11,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 11,
            end_col: 11,
        },
        Token {
            kind: TokenKind::Ident("f".into()),
            line: 6,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 6,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(400.0),
            line: 6,
            col: 5,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Newline,
            line: 6,
            col: 9,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Ident("g".into()),
            line: 7,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 7,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(2.0),
            line: 7,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Ident("em".into()),
            line: 7,
            col: 6,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 7,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("h".into()),
            line: 8,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 8,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Number(7.0),
            line: 8,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct(".".into()),
            line: 8,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Newline,
            line: 8,
            col: 7,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Eof,
            line: 9,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all(
            "a = 1\nb = 2.5\nc = rows.0.steps\nd = 1e300\ne = 2.5E-3\nf = 4e+2\ng = 2em\nh = 7.\n"
        ),
        Ok(expected)
    );
}

#[test]
fn c08_strings_escapes() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("s".into()),
            line: 1,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 1,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Str("he said \"hi\"\n\t\\ ` $".into()),
            line: 1,
            col: 5,
            end_col: 33,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 33,
            end_col: 33,
        },
        Token {
            kind: TokenKind::Ident("t".into()),
            line: 2,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Str("plain".into()),
            line: 2,
            col: 5,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Eof,
            line: 3,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("s = \"he said \\\"hi\\\"\\n\\t\\\\ \\` \\$\"\nt = \"plain\"\n"),
        Ok(expected)
    );
}

#[test]
fn c09_templates() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("t".into()),
            line: 1,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 1,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Template(
                "hello ${name} and ${f(\"}\")} and ${`inner ${x}`} done".into(),
            ),
            line: 1,
            col: 5,
            end_col: 59,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 59,
            end_col: 59,
        },
        Token {
            kind: TokenKind::Ident("u".into()),
            line: 2,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Template("plain".into()),
            line: 2,
            col: 5,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Eof,
            line: 3,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("t = `hello ${name} and ${f(\"}\")} and ${`inner ${x}`} done`\nu = `plain`\n"),
        Ok(expected)
    );
}

#[test]
fn c10_hex_colors() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("c".into()),
            line: 1,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 1,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Str("#fff".into()),
            line: 1,
            col: 5,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 9,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Ident("d".into()),
            line: 2,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Str("#ffff".into()),
            line: 2,
            col: 5,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 10,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("e".into()),
            line: 3,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 3,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Str("#1f9d62".into()),
            line: 3,
            col: 5,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 3,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Ident("f".into()),
            line: 4,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 4,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Str("#1f9d62ff".into()),
            line: 4,
            col: 5,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Newline,
            line: 4,
            col: 14,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Eof,
            line: 5,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("c = #fff\nd = #ffff\ne = #1f9d62\nf = #1f9d62ff\n"),
        Ok(expected)
    );
}

#[test]
fn c11_punct() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("if".into()),
            line: 1,
            col: 1,
            end_col: 3,
        },
        Token {
            kind: TokenKind::Ident("a".into()),
            line: 1,
            col: 4,
            end_col: 5,
        },
        Token {
            kind: TokenKind::Punct("==".into()),
            line: 1,
            col: 6,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("b".into()),
            line: 1,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Punct("&&".into()),
            line: 1,
            col: 11,
            end_col: 13,
        },
        Token {
            kind: TokenKind::Ident("c".into()),
            line: 1,
            col: 14,
            end_col: 15,
        },
        Token {
            kind: TokenKind::Punct("!=".into()),
            line: 1,
            col: 16,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Ident("d".into()),
            line: 1,
            col: 19,
            end_col: 20,
        },
        Token {
            kind: TokenKind::Punct("||".into()),
            line: 1,
            col: 21,
            end_col: 23,
        },
        Token {
            kind: TokenKind::Ident("e".into()),
            line: 1,
            col: 24,
            end_col: 25,
        },
        Token {
            kind: TokenKind::Punct("<=".into()),
            line: 1,
            col: 26,
            end_col: 28,
        },
        Token {
            kind: TokenKind::Ident("f".into()),
            line: 1,
            col: 29,
            end_col: 30,
        },
        Token {
            kind: TokenKind::Punct(">=".into()),
            line: 1,
            col: 31,
            end_col: 33,
        },
        Token {
            kind: TokenKind::Ident("g".into()),
            line: 1,
            col: 34,
            end_col: 35,
        },
        Token {
            kind: TokenKind::Punct("=>".into()),
            line: 1,
            col: 36,
            end_col: 38,
        },
        Token {
            kind: TokenKind::Ident("h".into()),
            line: 1,
            col: 39,
            end_col: 40,
        },
        Token {
            kind: TokenKind::Punct("?".into()),
            line: 1,
            col: 41,
            end_col: 42,
        },
        Token {
            kind: TokenKind::Ident("i".into()),
            line: 1,
            col: 43,
            end_col: 44,
        },
        Token {
            kind: TokenKind::Punct(":".into()),
            line: 1,
            col: 45,
            end_col: 46,
        },
        Token {
            kind: TokenKind::Ident("j".into()),
            line: 1,
            col: 47,
            end_col: 48,
        },
        Token {
            kind: TokenKind::Punct(".".into()),
            line: 1,
            col: 49,
            end_col: 50,
        },
        Token {
            kind: TokenKind::Ident("k".into()),
            line: 1,
            col: 51,
            end_col: 52,
        },
        Token {
            kind: TokenKind::Punct("!".into()),
            line: 1,
            col: 53,
            end_col: 54,
        },
        Token {
            kind: TokenKind::Ident("l".into()),
            line: 1,
            col: 55,
            end_col: 56,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 56,
            end_col: 56,
        },
        Token {
            kind: TokenKind::Punct("(".into()),
            line: 2,
            col: 1,
            end_col: 2,
        },
        Token {
            kind: TokenKind::Ident("x".into()),
            line: 2,
            col: 2,
            end_col: 3,
        },
        Token {
            kind: TokenKind::Punct(")".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Punct("[".into()),
            line: 2,
            col: 4,
            end_col: 5,
        },
        Token {
            kind: TokenKind::Ident("y".into()),
            line: 2,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("]".into()),
            line: 2,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Punct("{".into()),
            line: 2,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Ident("z".into()),
            line: 2,
            col: 8,
            end_col: 9,
        },
        Token {
            kind: TokenKind::Punct("}".into()),
            line: 2,
            col: 9,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Punct(",".into()),
            line: 2,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 13,
            end_col: 14,
        },
        Token {
            kind: TokenKind::Punct("+".into()),
            line: 2,
            col: 15,
            end_col: 16,
        },
        Token {
            kind: TokenKind::Punct("-".into()),
            line: 2,
            col: 17,
            end_col: 18,
        },
        Token {
            kind: TokenKind::Punct("*".into()),
            line: 2,
            col: 19,
            end_col: 20,
        },
        Token {
            kind: TokenKind::Punct("/".into()),
            line: 2,
            col: 21,
            end_col: 22,
        },
        Token {
            kind: TokenKind::Punct("%".into()),
            line: 2,
            col: 23,
            end_col: 24,
        },
        Token {
            kind: TokenKind::Punct("<".into()),
            line: 2,
            col: 25,
            end_col: 26,
        },
        Token {
            kind: TokenKind::Punct(">".into()),
            line: 2,
            col: 27,
            end_col: 28,
        },
        Token {
            kind: TokenKind::Newline,
            line: 2,
            col: 28,
            end_col: 28,
        },
        Token {
            kind: TokenKind::Eof,
            line: 3,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(tokenize_all("if a == b && c != d || e <= f >= g => h ? i : j . k ! l\n(x)[y]{z} , = + - * / % < >\n"), Ok(expected));
}

#[test]
fn c12_empty() {
    let expected = vec![Token {
        kind: TokenKind::Eof,
        line: 1,
        col: 1,
        end_col: 1,
    }];
    assert_eq!(tokenize_all(""), Ok(expected));
}

#[test]
fn c13_only_comment() {
    let expected = vec![Token {
        kind: TokenKind::Eof,
        line: 3,
        col: 1,
        end_col: 1,
    }];
    assert_eq!(tokenize_all("// only a comment\n\n"), Ok(expected));
}

#[test]
fn c17_bracket_block() {
    let expected = vec![
        Token {
            kind: TokenKind::Ident("component".into()),
            line: 1,
            col: 1,
            end_col: 10,
        },
        Token {
            kind: TokenKind::Ident("A".into()),
            line: 1,
            col: 11,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Newline,
            line: 1,
            col: 12,
            end_col: 12,
        },
        Token {
            kind: TokenKind::Indent,
            line: 2,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Ident("x".into()),
            line: 2,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 2,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("[".into()),
            line: 2,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 3,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct(",".into()),
            line: 3,
            col: 6,
            end_col: 7,
        },
        Token {
            kind: TokenKind::Number(2.0),
            line: 4,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Punct("]".into()),
            line: 5,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Newline,
            line: 5,
            col: 4,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Ident("y".into()),
            line: 6,
            col: 3,
            end_col: 4,
        },
        Token {
            kind: TokenKind::Punct("=".into()),
            line: 6,
            col: 5,
            end_col: 6,
        },
        Token {
            kind: TokenKind::Number(1.0),
            line: 6,
            col: 7,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Newline,
            line: 6,
            col: 8,
            end_col: 8,
        },
        Token {
            kind: TokenKind::Dedent,
            line: 7,
            col: 1,
            end_col: 1,
        },
        Token {
            kind: TokenKind::Eof,
            line: 7,
            col: 1,
            end_col: 1,
        },
    ];
    assert_eq!(
        tokenize_all("component A\n  x = [\n    1,\n    2\n  ]\n  y = 1\n"),
        Ok(expected)
    );
}

#[test]
fn e01_tab_indent() {
    let expected = vec![LexError {
        id: "syntax-tab-indent".into(),
        message: "indent with spaces, not tabs".into(),
        line: 2,
        col: 1,
    }];
    assert_eq!(tokenize_all("component A\n\tx = 1\n"), Err(expected));
}

#[test]
fn e02_bad_dedent() {
    let expected = vec![LexError {
        id: "syntax-bad-dedent".into(),
        message: "indentation does not match any enclosing level".into(),
        line: 4,
        col: 1,
    }];
    assert_eq!(
        tokenize_all("component A\n    x = 1\n      y = 2\n  z = 3\n"),
        Err(expected)
    );
}

#[test]
fn e03_number_overflow() {
    let expected = vec![LexError {
        id: "syntax-bad-number".into(),
        message: "`1e999` is not a number".into(),
        line: 1,
        col: 5,
    }];
    assert_eq!(tokenize_all("a = 1e999\n"), Err(expected));
}

#[test]
fn e04_bad_escape() {
    let expected = vec![LexError {
        id: "syntax-bad-escape".into(),
        message: "unknown escape `\\q`; a string accepts \\n \\t \\\" \\\\ \\` \\$".into(),
        line: 1,
        col: 5,
    }];
    assert_eq!(tokenize_all("s = \"bad \\q escape\"\n"), Err(expected));
}

#[test]
fn e05_unterminated_string() {
    let expected = vec![LexError {
        id: "syntax-unterminated-string".into(),
        message: "string never closes".into(),
        line: 1,
        col: 5,
    }];
    assert_eq!(tokenize_all("s = \"never closes\n"), Err(expected));
}

#[test]
fn e07_unterminated_template() {
    let expected = vec![LexError {
        id: "syntax-unterminated-template".into(),
        message: "template string never closes".into(),
        line: 1,
        col: 5,
    }];
    assert_eq!(tokenize_all("t = `never ${closes\n"), Err(expected));
}

#[test]
fn e08_hex_short() {
    let expected = vec![LexError { id: "syntax-unexpected-char".into(), message: "unexpected `#`: a hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment starts with `//`".into(), line: 1, col: 5 }];
    assert_eq!(tokenize_all("c = #12\n"), Err(expected));
}

#[test]
fn e10_unexpected_char() {
    let expected = vec![LexError {
        id: "syntax-unexpected-char".into(),
        message: "unexpected `@`".into(),
        line: 1,
        col: 7,
    }];
    assert_eq!(tokenize_all("a = 1 @ 2\n"), Err(expected));
}

#[test]
fn e11_multiple_errors_recovery() {
    let expected = vec![LexError { id: "syntax-unexpected-char".into(), message: "unexpected `@`".into(), line: 2, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `#`: a hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment starts with `//`".into(), line: 4, col: 5 }, LexError { id: "syntax-unexpected-char".into(), message: "unexpected `\\`".into(), line: 6, col: 5 }];
    assert_eq!(
        tokenize_all("a = 1\nb = @\nc = \"ok\"\nd = #12\ne = `fine`\nf = \\\n"),
        Err(expected)
    );
}
