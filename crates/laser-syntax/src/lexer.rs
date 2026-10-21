//! Lexer. Lane 1 implements this; the signature is the contract.

use crate::token::Token;
use laser_core::diag::Diagnostics;
use laser_core::FileId;

/// Lex one file. Lexical errors (`E_UNEXPECTED_CHARACTER`, unterminated
/// strings, bad escapes, `E_LONE_SURROGATE`) are reported and lexing
/// continues so later tokens are still produced.
pub fn lex(file: FileId, text: &str, diags: &mut Diagnostics) -> Vec<Token> {
    let _ = (file, text, diags);
    todo!("lane 1: lexer")
}
