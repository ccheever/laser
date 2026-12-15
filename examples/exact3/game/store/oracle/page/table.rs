use crate::pinned_page::{Kind, Slot, Table, HEAD};
use exact_game_data::{DecodeError, Reader};
use exact_game_store::Work;
use std::{cell::Cell, mem::size_of, rc::Rc};

fn masks(rows: usize, seed: &mut u32) {
    let kind = Rc::new(Kind::derived::<()>(1, "marker", rows));
    let mut table = Table::new(kind.clone());
    let slot = kind.alloc(&Work::default());
    table.slots.push(Cell::new(slot));
    for i in 0..96 {
        let row = [0, 63, 64, 127, 511, 1, 64, crate::next(seed) as usize][i % 8] % rows;
        let start = [0, row, row + 1, rows, crate::next(seed) as usize % rows][i % 5];
        let before = table.has(row as u32);
        // SAFETY: table pins an exclusive page of zero-sized Copy markers.
        // The raw row and presence word refer to disjoint areas of this page.
        unsafe {
            let word = &Kind::mask(slot.ptr)[row / 64];
            kind.row(slot.ptr, row).cast::<()>().write(());
            word.set(word.get() | (1 << (row % 64)));
            let next = kind.present(slot.ptr).find(|&r| r >= start);
            println!(
                "page_bits,{rows},{row},{start},{},{},{},{}",
                before as u32,
                table.has(row as u32) as u32,
                table.len(),
                next.map_or(u32::MAX, |r| r as u32)
            );
        }
    }
}

fn decode(rows: usize, len: u32, runs: [u32; 4], each: usize, bytes: usize, short: bool) {
    let kind = Rc::new(Kind::saved::<u8>(1, "byte", rows));
    let work = Work::default();
    let mut wire: Vec<_> = [2].into_iter().chain(runs).flat_map(u32::to_le_bytes).collect();
    wire.resize(if short { 7 } else { wire.len() + bytes }, 0);
    let mut reader = Reader::new(&wire);
    let decoded = Table::decode(&kind, &mut reader, len, None, (each != 0).then_some(each), &work);
    let (status, slots, pages, live) = match decoded {
        Ok(t) => (0, t.slots.len(), work.counters().pages_allocated(), t.len()),
        Err(DecodeError::Invalid { what, .. }) => (match what {
            "run count exceeds remaining input bytes" => 4,
            "runs of rows in order, within the entities ever made" => 5,
            "a generation for every entity ever made" => 1,
            "table row count exceeds remaining input bytes" => 2,
            "table allocation exceeds remaining input budget" => 3,
            _ => panic!("unexpected decode refusal {what}"),
        }, 0, 0, 0),
        Err(e) => panic!("unexpected error {e:?}"),
    };
    let [a, b, c, d] = runs;
    let headers = wire.len() - 4;
    let slot = size_of::<Cell<Slot>>();
    let layout = HEAD + kind.page_bytes() as usize;
    println!("table,{rows},{len},{a},{b},{c},{d},{each},{bytes},{headers},{slot},{layout},{status},{slots},{pages},{live}");
}

pub fn trace() {
    let mut seed = 1193003;
    for rows in [64, 512] {
        masks(rows, &mut seed);
        let r = rows as u32;
        decode(rows, 2, [0, 1, 1, 1], 0, 0, true);
        for runs in [
            [0, 0, 2, 1], [2, 1, 0, 1], [1, 2, 2, 2], [1, 1, u32::MAX - 1, 3],
            [0, 1, 1, 1], [1, 1, r - 1, 2], [0, r, r, 1], [0, r + 1, r + 1, 2],
            [0, 1, 2 * r, 1], [0, 1, r * 65536, 1], [r * 512, 1, r * 512 + 1, 1],
            [1, 1, u32::MAX - 1, 1],
        ] {
            for (each, bytes) in [(0, 0), (0, 2), (0, 3), (0, rows + 3), (4, 4)] {
                decode(rows, u32::MAX, runs, each, bytes, false);
            }
        }
        for _ in 0..96 {
            let a = crate::next(&mut seed) % (r * 2);
            let b = crate::next(&mut seed) % 16;
            let c = a + crate::next(&mut seed) % (r * 2);
            let d = crate::next(&mut seed) % 16;
            let n = crate::next(&mut seed) % (r * 4);
            let bytes = crate::next(&mut seed) as usize % 32;
            decode(rows, n, [a, b, c, d], 0, bytes, false);
        }
    }
}

#[derive(Clone, Copy)]
#[repr(align(128))]
struct Aligned([u8; 9]);

#[derive(Clone, Copy)]
#[repr(align(256))]
struct Empty;

fn layout<T: Copy + 'static>(rows: usize) {
    let kind = std::panic::catch_unwind(|| Kind::derived::<T>(5, "layout", rows));
    let (ok, offset, bytes) = match kind {
        Ok(k) => (1, k.offset as u64, k.page_bytes()),
        Err(_) => (0, 0, 0),
    };
    let stride = size_of::<T>() as u64;
    let alignment = std::mem::align_of::<T>() as u64;
    super::emit("layout", &[rows as u64, stride, alignment, ok, offset, bytes]);
}

pub fn layouts() {
    for n in [0, 1, 63, 64, 65, 511, 512, 513] {
        layout::<()>(n);
        layout::<u8>(n);
        layout::<u64>(n);
        layout::<[u8; 13]>(n);
        layout::<Aligned>(n);
        layout::<Empty>(n);
    }
}

// Allocator backing is derived from the already validated table, not from
// the incoming component's rows per page. Supply complete backing tables.
pub fn markers() {
    for rows in [64usize, 512] {
        for slots in [1u32, 2, 16, 55, 56, 57, 59, 60, 61, 64, 65, 256] {
            let len = rows as u32 * slots;
            for backing in [0usize, 64, 512] {
                let work = Work::default();
                let base = if backing == 0 {
                    None
                } else {
                    let kind = Rc::new(Kind::saved::<()>(1, "live", backing));
                    let mut wire: Vec<_> = [1, 0, len].into_iter().flat_map(u32::to_le_bytes).collect();
                    let pages = (len as usize).div_ceil(backing);
                    wire.resize(wire.len() + 2 * pages, 0);
                    Some(Table::decode(&kind, &mut Reader::new(&wire), len, None, None, &work).unwrap())
                };
                let prior = base.as_ref().map_or(0, |table| table.slots.len());
                let kind = Rc::new(Kind::saved::<()>(2, "tag", rows));
                let bytes: Vec<_> = [2, 0, 1, len - 1, 1].into_iter().flat_map(u32::to_le_bytes).collect();
                let within = base.as_ref().map(|table| (table, "outside"));
                work.reset();
                let mut reader = Reader::new(&bytes);
                let result = Table::decode(&kind, &mut reader, len, within, None, &work);
                let code = match result {
                    Ok(table) => {
                        assert!(table.has(0) && table.has(len - 1));
                        assert_eq!(table.len(), 2);
                        assert_eq!(table.slots.len(), slots as usize);
                        0
                    }
                    Err(DecodeError::Invalid { at: 20, what: "table allocation exceeds remaining input budget" }) => {
                        assert_eq!(work.counters().pages_allocated(), 0);
                        3
                    }
                    Err(e) => panic!("{e:?}"),
                };
                let slot = size_of::<Cell<Slot>>();
                println!("marker,{rows},{len},{slot},{prior},{backing},{code},{},{}",
                         work.counters().pages_allocated(), reader.position());
            }
        }
        for n in [1u32, 64, 65, 512, 513, 1024] {
            for short in [false, true] {
                let kind = Rc::new(Kind::saved::<u32>(3, "generation", rows));
                let mut wire: Vec<_> = [1, 0, n].into_iter().flat_map(u32::to_le_bytes).collect();
                let remaining = 4 * n as usize - usize::from(short);
                wire.resize(wire.len() + remaining, 0);
                let work = Work::default();
                let result = Table::decode(&kind, &mut Reader::new(&wire), n, None, Some(4), &work);
                let code = match result {
                    Ok(t) => { assert_eq!(t.len(), n as usize); 0 }
                    Err(DecodeError::Invalid { at: 12, what: "a generation for every entity ever made" }) => 1,
                    Err(DecodeError::Invalid { at: 12, what: "table allocation exceeds remaining input budget" }) => 3,
                    Err(e) => panic!("{e:?}"),
                };
                let slot = size_of::<Cell<Slot>>();
                println!("generations,{rows},{n},{slot},{remaining},{code},{}", work.counters().pages_allocated());
            }
        }
    }
}
