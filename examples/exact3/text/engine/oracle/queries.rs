extern crate alloc;
#[macro_use]
#[path = "stock/text/engine/src/work.rs"]
mod work;
#[path = "stock/text/engine/src/items.rs"]
mod items;
#[path = "stock/text/engine/src/whitespace.rs"]
mod phase;
use exact_layout::{Direction, LayoutUnit, NodeKey, TextStyle};
use exact_text::bidi;
use items::*;

fn words(data: &mut Vec<u8>, row: &[u32]) {
    for n in row {
        data.extend(n.to_le_bytes());
    }
}

include!("inline.rs");
include!("edges.rs");

fn main() {
    inline_cases();
    edge_cases();
}
