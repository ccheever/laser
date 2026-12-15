// The debug iterator visits every row of every reserved page, including
// the empty rows a lookup through PagedColumn does not expose.
use super::{slot::{PagedColumn, SlotId}, CoreFault};

pub fn snapshot() {
    let mut c = PagedColumn::<u64>::default();
    let mut data = Vec::new();
    let mut rows = 0;
    for (op, slot, generation, value) in [
        (2u32, 0, 0, 0),
        (1, 65535, 7, u64::MAX),
        (1, 65, 2, 8),
        (1, 64, 1, 0),
        (1, 1, u32::MAX, 3),
        (1, 65, 3, 42),
        (2, 127, 0, 0),
        (2, 64, 0, 0),
        (1, 195, 9, 4),
        (2, 0, 0, 0),
        (2, 65535, 0, 0),
        (2, 192, 0, 0),
        (1, 65536, 0, 0),
    ] {
        let result = match op {
            1 => c.insert(SlotId { slot, generation }, value),
            2 => c.rows.discard_page(slot),
            _ => unreachable!(),
        };
        let status = match result {
            Ok(()) => 0u32,
            Err(CoreFault::OutOfBounds) => 10,
            Err(CoreFault::AllocationRefused) => 11,
            Err(CoreFault::StaleSlot) => 17,
            Err(e) => panic!("{e:?}"),
        };
        let count = c.rows.rows().count() as u32;
        rows += count;
        for n in [op, slot, generation, status, count] {
            data.extend(n.to_le_bytes());
        }
        data.extend(value.to_le_bytes());
        for (index, cell) in c.rows.rows() {
            let (g, word) = cell.unwrap_or_default();
            data.extend(index.to_le_bytes());
            data.extend(u32::from(cell.is_some()).to_le_bytes());
            data.extend(g.to_le_bytes());
            data.extend(word.to_le_bytes());
        }
    }
    println!("Rust sparse column rows {rows}");
    std::fs::write("pages.bin", data).unwrap();
}
