// Compare the actual decode adapters with both public Entity and the private
// Table decoder from the pin. The two tables never share addresses or state.
#![allow(dead_code, unused_imports)]
use exact_game_data::{Data, DecodeError, Reader, Writer};
use exact_game_store::{Entity, Work};
use std::rc::Rc;

mod component {
    pub use exact_game_store::Class;
}
mod work {
    pub use exact_game_store::{Count, Work};
}
mod k {
    include!(env!("STORE_BINDINGS"));
}
#[path = "../../../../../../rust/game/store/src/page.rs"]
mod original;
include!(env!("STORE_NATIVE_MODS"));

mod bytes;

const SEED: u32 = 0x1183_0043;
struct Stream(u32);
impl Stream {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

// Each accepted result includes every initialized row in order, its index
// and canonical bytes. Each refusal includes the offset, variant and text.
type Outcome = (usize, Result<(usize, Vec<u8>), DecodeError>);
macro_rules! decoder {
    ($name:ident, $module:ident) => {
        mod $name {
            use super::$module::{Kind, Table};
            use super::*;
            pub fn kind(which: usize, rows: usize) -> Rc<Kind> {
                Rc::new(match which {
                    0 => Kind::saved::<u8>(1, "byte", rows),
                    1 => Kind::saved::<bool>(1, "bool", rows),
                    2 => Kind::saved::<u32>(1, "word", rows),
                    _ => Kind::saved::<()>(1, "marker", rows),
                })
            }
            pub fn mask(rows: usize, work: &Work) -> Table {
                let input = [3u32, 0, 72, 75, 64, 501, 36]
                    .map(u32::to_le_bytes)
                    .concat();
                Table::decode(
                    &kind(3, rows),
                    &mut Reader::new(&input),
                    1024,
                    None,
                    None,
                    work,
                )
                .unwrap()
            }
            pub fn read(
                kind: &Rc<Kind>,
                mask: Option<&Table>,
                work: &Work,
                input: &[u8],
                offset: usize,
                len: u32,
                each: Option<usize>,
            ) -> Outcome {
                let mut r = Reader::new(input);
                r.take(offset).unwrap();
                let decoded = Table::decode(
                    kind,
                    &mut r,
                    len,
                    mask.map(|m| (m, "outside backing table")),
                    each,
                    work,
                );
                let result = decoded.map(|table| {
                    let mut w = Writer::new();
                    for p in 0..table.slots.len() {
                        let ptr = table.slot(p).ptr;
                        if ptr.is_null() {
                            continue;
                        }
                        // SAFETY: the decoded table retains the page. Its initialized
                        // mask identifies rows of this exact kind throughout encoding.
                        unsafe {
                            for row in kind.present(ptr) {
                                w.u32((p * kind.page_rows() + row) as u32);
                                kind.encode_row(ptr, row, &mut w);
                            }
                        }
                    }
                    (table.slots.len(), w.as_bytes().to_vec())
                });
                (r.position(), result)
            }
        }
    };
}
impl original::Kind {
    fn page_rows(&self) -> usize {
        self.rows
    }
}
decoder!(stock, original);
decoder!(adapted, native_page);

fn main() {
    let n: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut random = Stream(SEED);
    let (a, b) = (Work::default(), Work::default());
    let kinds = |i: usize| if i < 4 { 64 } else { 512 };
    let left: Vec<_> = (0..8).map(|i| stock::kind(i % 4, kinds(i))).collect();
    let right: Vec<_> = (0..8).map(|i| adapted::kind(i % 4, kinds(i))).collect();
    let backing = [stock::mask(64, &a), stock::mask(512, &a)];
    let other = [adapted::mask(64, &b), adapted::mask(512, &b)];
    let mut bytes = Vec::with_capacity(2048);
    let (mut entities, mut tables, mut entity_ok, mut table_ok) = (0, 0, 0, 0);
    let mut bytes_seed = Stream(SEED ^ 0x1193_0003);
    let (mut messages, mut receipts, mut byte_cases) = (0, 0, 0);
    let mut pair = [Writer::new(), Writer::new()];
    let mut differences = 0;
    for case in 0..n {
        let state = random.0;
        let offset = (random.next() % 8) as usize;
        let mut raw = [0; 24];
        for part in raw.chunks_exact_mut(4) {
            part.copy_from_slice(&random.next().to_le_bytes());
        }
        raw[offset] = case as u8;
        let input = &raw[..offset + (random.next() % 17) as usize];
        let (mut r, mut s) = (Reader::new(input), Reader::new(input));
        r.take(offset).unwrap();
        s.take(offset).unwrap();
        let rust = Entity::decode(&mut r).map(|e| (e.index, e.generation));
        let actual = native_component::Entity::decode(&mut s).map(|e| (e.index, e.generation));
        assert!(rust == actual && r.position() == s.position(),
            "Entity case={case} state={state} offset={offset} input={input:?} stock={rust:?} K={actual:?} positions={:?}", (r.position(),s.position()));
        entities += 1;
        entity_ok += u32::from(rust.is_ok());

        let which = (random.next() % 8) as usize;
        let rows = kinds(which) as u32;
        let mask = match random.next() % 4 {
            0 => Some(0),
            1 => Some(1),
            _ => None,
        };
        let each = match random.next() % 16 {
            0 => Some(1),
            1 => Some(4),
            2 => Some(usize::MAX),
            _ => None,
        };
        let mode = random.next() % 20;
        let len = if mode == 0 {
            u32::MAX
        } else if mode < 3 {
            random.next() % 1024
        } else {
            1024
        };
        let runs = random.next() % 5;
        bytes.clear();
        bytes.extend_from_slice(&raw[..offset]);
        let count = match mode {
            3 => u32::MAX,
            4 => random.next(),
            _ => runs,
        };
        bytes.extend_from_slice(&count.to_le_bytes());
        let mut next = 0u32;
        for ordinal in 0..runs {
            let gap = random.next() % 8;
            let start = match (mode, ordinal) {
                (0, _) => u32::MAX - gap,
                (5, _) => random.next(),
                (6, 1) => 0,
                (7, 0) => 63,
                (8, 0) => 511,
                (9, 0) => rows - 1,
                (10, 0) => 501,
                (11, 0) => 71,
                _ => next.saturating_add(gap),
            };
            let width = match mode {
                1 => u32::MAX,
                2 => 0,
                7..=9 => 1 + random.next() % 70,
                _ => 1 + random.next() % 8,
            };
            bytes.extend_from_slice(&start.to_le_bytes());
            bytes.extend_from_slice(&width.to_le_bytes());
            next = start.saturating_add(width);
        }
        if mode == 12 || mode == 13 {
            bytes.truncate(offset + (random.next() as usize % (bytes.len() - offset)));
        } else {
            for i in 0..random.next() % 81 {
                bytes.push(if i == 0 {
                    case as u8
                } else if mode == 14 {
                    (random.next() & 1) as u8
                } else {
                    random.next() as u8
                });
            }
        }
        let lhs = stock::read(
            &left[which],
            mask.map(|i| &backing[i]),
            &a,
            &bytes,
            offset,
            len,
            each,
        );
        let rhs = adapted::read(
            &right[which],
            mask.map(|i| &other[i]),
            &b,
            &bytes,
            offset,
            len,
            each,
        );
        assert_eq!(lhs, rhs, "Table case={case} state={state} kind={which} within={mask:?} len={len} each={each:?} offset={offset} input={bytes:?}");
        let (text, receipt) = bytes::compare(case, &mut bytes_seed, &bytes);
        messages += u32::from(text);
        receipts += u32::from(receipt);
        // Independent of the table's result. Include missing zero-size
        // values and mutate either end of otherwise identical byte strings.
        let both = [true, true];
        let present = match case % 10 {
            0 => [false, false],
            1 => [false, true],
            2 => [true, false],
            _ => both,
        };
        for (side, w) in pair.iter_mut().enumerate() {
            w.clear();
            if present[side] && case % 10 > 2 {
                w.raw(&bytes);
            }
        }
        match case % 10 {
            3 => pair[0].u8(case as u8),
            4 => pair[1].u8(case as u8),
            5 | 6 if !bytes.is_empty() => {
                let at = if case % 10 == 5 { 0 } else { bytes.len() - 1 };
                pair[1].clear();
                pair[1].raw(&bytes[..at]);
                pair[1].u8(bytes[at] ^ 1);
                pair[1].raw(&bytes[at + 1..]);
            }
            _ => {}
        }
        let (a, b) = (pair[0].as_bytes(), pair[1].as_bytes());
        let actual = k::gs_paged_different(a, b, present[0], present[1]).unwrap();
        assert_eq!(
            stock_diff(&pair, present),
            actual,
            "Paged case={case} state={state} present={present:?} a={a:?} b={b:?}"
        );
        differences += u32::from(actual);
        byte_cases += 1;
        tables += 1;
        table_ok += u32::from(lhs.1.is_ok());
    }
    println!(
        "{SEED},{entities},{entity_ok},{tables},{table_ok},{byte_cases},{messages},{receipts},{differences}"
    );
}
