// Inputs are recovered per owner, in order. Use monotonically assigned
// payload handles because Pages never inspects the Rust value V.
use exact_layout::*;
use std::io::{BufWriter, Write};
use std::path::Path;
struct Key(u128);
impl PageKey for Key {
    fn slot(&self) -> u128 {
        self.0
    }
}

fn actions(path: &Path, mut apply: impl FnMut(&[(u32, u128)])) {
    let source = std::fs::read(path).unwrap();
    let mut rest = source.as_slice();
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        rest = &rest[4..];
        let mut seq = Vec::with_capacity(n);
        for input in rest[..n * 20].chunks_exact(20) {
            seq.push((
                u32::from_le_bytes(input[..4].try_into().unwrap()),
                u128::from_le_bytes(input[4..20].try_into().unwrap()),
            ));
        }
        apply(&seq);
        rest = &rest[n * 20..];
    }
}
fn store(file: &mut impl Write, values: &[u32]) {
    for word in values {
        file.write_all(&word.to_le_bytes()).unwrap();
    }
}
fn marks(file: &mut impl Write, sequence: &[(u32, u128)]) {
    let arena = FragmentArena::default();
    let mut marks = NodeMarks::default();
    store(file, &[sequence.len() as u32]);
    for &(op, key) in sequence {
        assert_eq!(key >> 64, 0);
        let node = NodeKey {
            index: key as u32,
            generation: (key >> 32) as u32,
        };
        let answer = match op {
            10 => marks.insert(node) as u32,
            11 => marks.contains(&node) as u32,
            12 => marks.len() as u32,
            13 => marks.is_empty() as u32,
            14 => {
                marks.clear();
                0
            }
            15 => {
                marks.reclaim(&arena);
                0
            }
            _ => unreachable!(),
        };
        store(
            file,
            &[op, node.index, node.generation, answer, marks.len() as u32],
        );
    }
}
fn pages(file: &mut impl Write, sequence: &[(u32, u128)]) {
    let mut table = Pages::<u32>::default();
    store(file, &[sequence.len() as u32]);
    for (i, &(op, number)) in sequence.iter().enumerate() {
        let key = Key(number);
        let mut handle = i as u32 + 1;
        let mut made = false;
        let answer = match op {
            20 | 22 => table.insert(key, handle),
            21 => Some(*table.get_or_insert_with(key, || {
                made = true;
                handle
            })),
            23 => table.remove(&key),
            24 => table.get(&key).copied(),
            25 => table.get_mut(&key).copied(),
            26 => table.pop(),
            27 => Some(table.len() as u32),
            28 => Some(table.is_empty() as u32),
            29 => Some(table.iter().fold(0u32, |h, (slot, v)| {
                let key = (slot as u32)
                    ^ ((slot >> 32) as u32)
                    ^ ((slot >> 64) as u32)
                    ^ ((slot >> 96) as u32);
                h.wrapping_mul(65599) ^ key ^ v
            })),
            30 => {
                let arena = FragmentArena::default();
                std::mem::take(&mut table).retire(&arena);
                handle = arena.release_queue().drain(usize::MAX) as u32;
                None
            }
            _ => unreachable!(),
        };
        store(
            file,
            &[
                op,
                number as u32,
                (number >> 32) as u32,
                (number >> 64) as u32,
                (number >> 96) as u32,
                handle,
                answer.is_some() as u32,
                answer.unwrap_or(0),
                made as u32,
                table.len() as u32,
            ],
        );
    }
}
// A destructor reports which payload was consumed during a single
// charge. This small owner has no queued directory chunks.
fn drops(file: &mut impl Write) {
    use std::{cell::Cell, rc::Rc};
    struct Payload(u32, Rc<Cell<u32>>);
    impl Drop for Payload {
        fn drop(&mut self) {
            assert_eq!(self.1.replace(self.0), 0);
        }
    }
    let log = Rc::new(Cell::new(0));
    let arena = FragmentArena::default();
    let mut table = Pages::default();
    let keys = [0, 5, 255, 256, 259, 0x8000000000000001u64];
    store(file, &[keys.len() as u32 + 1]);
    for (i, key) in keys.into_iter().enumerate() {
        let handle = i as u32 + 1;
        assert!(
            table
                .insert(Key(key as u128), Payload(handle, log.clone()))
                .is_none()
        );
        store(
            file,
            &[
                20,
                key as u32,
                (key >> 32) as u32,
                0,
                0,
                handle,
                0,
                0,
                0,
                table.len() as u32,
            ],
        );
    }
    table.retire(&arena);
    let mut steps = 0;
    let mut hash = 0u32;
    while arena.release_queue().drain(1) != 0 {
        hash = hash.wrapping_mul(65599) ^ log.replace(0);
        steps += 1;
    }
    store(file, &[34, 0, 0, 0, 0, steps, 1, hash, 0, 0]);
}
fn main() {
    let root = std::env::args().nth(1).unwrap();
    let root = Path::new(&root);
    let mut marks_out = BufWriter::new(std::fs::File::create(root.join("marks.bin")).unwrap());
    let mut pages_out = BufWriter::new(std::fs::File::create(root.join("pages.bin")).unwrap());
    actions(&root.join("marks.in"), |seq| marks(&mut marks_out, seq));
    actions(&root.join("pages.in"), |seq| pages(&mut pages_out, seq));
    let mut seq = vec![(13, 0), (11, 0)];
    for key in [
        0,
        1,
        63,
        64,
        65,
        127,
        128,
        255,
        256,
        1 << 31,
        1 << 32,
        1 << 63,
        u64::MAX as u128,
    ] {
        seq.extend([(11, key), (10, key), (10, key), (11, key), (12, 0)]);
    }
    seq.extend([(15, 0), (11, 1), (10, 1), (14, 0), (13, 0)]);
    marks(&mut marks_out, &seq);
    let mut seed = 0x20345u64;
    for size in [1, 32, 129, 513, 1100] {
        let mut seq = Vec::new();
        for _ in 0..size {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = u128::from(seed);
            seq.extend([(11, key), (10, key), (11, key)]);
        }
        seq.extend([(15, 0), (13, 0), (10, 1), (12, 0)]);
        marks(&mut marks_out, &seq);
    }
    let mut seq = vec![(26, 0), (28, 0), (29, 0)];
    for key in [
        0,
        1,
        255,
        256,
        257,
        511,
        512,
        1 << 32,
        1 << 63,
        1 << 64,
        1 << 95,
        1 << 127,
        u128::MAX,
    ] {
        seq.extend([
            (24, key),
            (20, key),
            (21, key),
            (20, key),
            (25, key),
            (29, 0),
        ]);
    }
    seq.extend([
        (23, 256),
        (23, 257),
        (23, 511),
        (29, 0),
        (26, 0),
        (21, 256),
        (30, 0),
    ]);
    pages(&mut pages_out, &seq);
    drops(&mut pages_out);
    for size in [0, 1, 8, 9, 1024, 1025, 2049, 2304] {
        let mut seq: Vec<_> = (0..size).map(|i| (20, (i as u128) << 8)).collect();
        seq.push((30, 0));
        pages(&mut pages_out, &seq);
        let mut seq: Vec<_> = (0..size).map(|i| (20, (i as u128 + 1) << 96)).collect();
        seq.push((30, 0));
        pages(&mut pages_out, &seq);
    }
    for _ in 0..24 {
        let mut seq = vec![];
        for i in 0..512 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = u128::from(seed % 1024);
            let op = [20, 21, 23, 24, 25, 26, 27, 28, 29][(seed >> 48) as usize % 9];
            seq.push((op, key));
            if i % 29 == 0 {
                seq.push((20, u128::from(seed) << 64));
            }
        }
        pages(&mut pages_out, &seq);
    }
}
