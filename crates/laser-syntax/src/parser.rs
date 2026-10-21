//! Parser. Lane 1 implements this; the signature is the contract.

use crate::ast::File;
use laser_core::diag::Diagnostics;
use laser_core::FileId;

/// Parse one file. Node ids are assigned in preorder starting at
/// `first_node_id`, so a package can parse several files without collisions;
/// the returned `u32` is the next unused id.
pub fn parse_file(file: FileId, text: &str, first_node_id: u32, diags: &mut Diagnostics) -> (File, u32) {
    let _ = (file, text, first_node_id, diags);
    todo!("lane 1: parser")
}
