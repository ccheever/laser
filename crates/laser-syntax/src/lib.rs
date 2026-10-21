//! Lexing, parsing, and canonical printing of Laser source.
//!
//! Entry points: [`parse_file`] returns an AST plus every diagnostic the
//! parser found, recovering at item boundaries so one bad item does not hide
//! the rest; [`print_file`] writes the one canonical spelling that
//! `laser fmt` enforces.
//! @ref LLP 0001.003#1-the-laser-command — `laser fmt` is the canonical writer

pub mod ast;
pub mod forms;
pub mod ident;
pub mod lexer;
pub mod parser;
pub mod printer;
pub mod token;

pub use ast::File;
pub use forms::assign_forms;
pub use ident::{assign_ids, duplicate_ids};
pub use lexer::lex;
pub use parser::parse_file;
pub use printer::{print_file, print_file_with_source};
