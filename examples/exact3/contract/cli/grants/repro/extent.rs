// Run separately on a 64-bit Linux host with demand-zero allocation.
// Only lengths cross into the computation. No pages of input are read.
#[path = "abi/extent.rs"]
mod extent;
use extent::{LaserError, cli_grant_extent};

fn main() {
    let n = u32::MAX as usize;
    let bytes = vec![0u8; n + 1];
    let last = cli_grant_extent(&bytes[..n]);
    let whole = cli_grant_extent(&bytes);
    let split: u64 = bytes.chunks(n).map(|s| cli_grant_extent(s).unwrap()).sum();
    println!("{last:?} {whole:?} {split}");
    assert_eq!(last, Ok(n as u64));
    assert_eq!(whole, Err(LaserError::OverflowTrap));
    assert_eq!(split, bytes.len() as u64);
}
