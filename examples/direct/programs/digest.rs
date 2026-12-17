//! @ref LLP 0048.004#revision — use the repository digest over raw
//! listing bytes and over physical instruction words in program order.
#[path = "../../../crates/laser-sunfish/src/blake3.rs"]
mod blake3;
use std::io::{self, Read};
fn main() {
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes).unwrap();
    println!("{}", blake3::blake3_hex(&bytes));
}
