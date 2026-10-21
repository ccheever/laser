//! Canonical printer. Lane 1 implements this; the signature is the contract.

use crate::ast::File;

/// Print the one canonical spelling. `print_file(parse(print_file(x))) ==
/// print_file(x)` for every file that parses.
pub fn print_file(file: &File) -> String {
    let _ = file;
    todo!("lane 1: printer")
}
