/// Check the immutable snapshot style column.
pub fn admits(row: StyleId) -> bool {
    cli_k::cli_snapshot_admits(row as u32).expect("snapshot style lookup")
}

/// Check the immutable snapshot property column.
pub fn admits_prop(row: PropId) -> bool {
    cli_k::cli_snapshot_admits_prop(row as u32).expect("snapshot property lookup")
}
