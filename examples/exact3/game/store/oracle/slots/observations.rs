use crate::pinned_page::{Kind, Slot, Table};
use exact_game_store::Work;
use std::{cell::Cell, io::Write, rc::Rc};

// Exercise the original private Table with actual allocated pages, holes,
// replacements, snapshots and an old capture held over a later write.
pub fn trace() {
    let mut dst = std::fs::File::create(std::env::var("SLOTS_VECTORS").unwrap()).unwrap();
    for rows in [64, 512] {
        let kind = Rc::new(Kind::derived::<()>(1, "marker", rows));
        let work = Work::default();
        let mut table = Table::new(kind.clone());
        let mut old = table.clone();
        for page in [0, 8, 2, 63, 64, 0, 64, 9, 127, 128, 128, 1, 3] {
            let size = table.slots.len().max(page + 1);
            table.slots.resize(size, Cell::new(Slot::NONE));
            let slot = kind.alloc(&work);
            let retired = table.slots[page].replace(slot);
            kind.release(retired);
            let previous = old.slot(page);
            let was = if previous.ptr.is_null() { u32::MAX } else { previous.id };
            let live = table.slots.iter().filter(|s| !s.get().ptr.is_null()).count();
            for probe in [0, page, page + 1, size - 1, size] {
                let read = table.slot(probe);
                let got = if read.ptr.is_null() { u32::MAX } else { read.id };
                writeln!(dst, "{rows},{size},{page},{},{live},{probe},{got},{was}", slot.id).unwrap();
            }
            old = table.clone();
        }
    }
}
