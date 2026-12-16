#![forbid(unsafe_code)]
use exact_layout::*;
use exact_layout_unit::LayoutUnit as U;
use std::collections::VecDeque;
use std::hint::black_box;
use std::mem::{size_of, size_of_val};
use std::time::Instant;

type Row = [u64; 17];

// Same projection and growth policy as the K queue, expressed in Rust.
fn words(e: OutOfFlow) -> Row {
    let mut a = [0; 17];
    let bits = |x: U| x.raw() as u32 as u64;
    a[0] = e.node.index as u64 | (e.node.generation as u64) << 32;
    a[1] = bits(e.static_position.x);
    a[2] = bits(e.static_position.y);
    a[3] = e.static_writing.mode as u64;
    a[4] = e.static_writing.direction as u64;
    if let Some(r) = e.static_rect {
        a[5..10].copy_from_slice(&[
            1,
            bits(r.size.width),
            bits(r.size.height),
            r.align[0] as u64,
            r.align[1] as u64,
        ]);
    }
    if let Some(c) = e.containing_block {
        let b = c.padding_box;
        a[10..].copy_from_slice(&[
            1,
            bits(b.x),
            bits(b.y),
            bits(b.width),
            bits(b.height),
            c.writing.mode as u64,
            c.writing.direction as u64,
        ]);
    }
    a
}

#[derive(Default)]
struct Packed {
    rows: Vec<Row>,
    head: u32,
    count: u32,
}

trait Queue: Default {
    fn put(&mut self, e: OutOfFlow);
    fn get(&mut self) -> OutOfFlow;
    fn bytes(&self) -> usize;
}
impl Queue for Packed {
    fn put(&mut self, e: OutOfFlow) {
        let len = self.rows.len();
        if (self.head + self.count) as usize == len {
            if self.head >= self.count && len != 0 {
                self.rows.copy_within(self.head as usize.., 0);
                self.head = 0;
            } else {
                self.rows.resize((len * 2).max(2), [0; 17]);
            }
        }
        self.rows[(self.head + self.count) as usize] = words(e);
        self.count += 1;
    }
    fn get(&mut self) -> OutOfFlow {
        let e = pending_entry(&self.rows[self.head as usize]);
        self.count -= 1;
        self.head = if self.count == 0 { 0 } else { self.head + 1 };
        e
    }
    fn bytes(&self) -> usize {
        size_of_val(self) + self.rows.capacity() * size_of::<Row>()
    }
}
impl Queue for VecDeque<OutOfFlow> {
    fn put(&mut self, e: OutOfFlow) {
        self.push_back(e)
    }
    fn get(&mut self) -> OutOfFlow {
        self.pop_front().unwrap()
    }
    fn bytes(&self) -> usize {
        size_of_val(self) + self.capacity() * size_of::<OutOfFlow>()
    }
}
impl Queue for PendingEntries {
    fn put(&mut self, e: OutOfFlow) {
        self.push_back(e)
    }
    fn get(&mut self) -> OutOfFlow {
        self.pop_front().unwrap()
    }
    fn bytes(&self) -> usize {
        size_of_val(self) + self.slots.capacity() * 8
    }
}

fn queue<Q: Queue>(input: &[OutOfFlow], repeats: usize) -> (u64, usize) {
    let mut q = Q::default();
    let mut sum = 0;
    for _ in 0..repeats {
        for batch in [0..16, 16..24] {
            let n = if batch.start == 0 { 8 } else { 16 };
            for e in &input[batch] {
                q.put(black_box(*e));
            }
            for _ in 0..n {
                let e = black_box(q.get());
                sum += e.node.index as u64;
            }
        }
    }
    (sum, q.bytes())
}

fn children(arm: usize, tree: &SimpleTree, node: NodeKey) -> (u64, usize) {
    type Open = fn(NodeKey) -> BoxChildren;
    let methods = black_box([BoxChildren::new as Open, BoxChildren::measured]);
    let frames = [
        flex_k::fx_f_open(0, 0).unwrap(),
        flex_k::fx_f_open(1, 0).unwrap(),
    ];
    assert_eq!((frames[0].measured, frames[1].measured), (0, 1));
    let mut raw = 0;
    for i in 0..32768 {
        let mode = black_box(i % 2);
        let key = black_box(node);
        let walk = match arm {
            0 | 1 => methods[mode](key),
            2 => {
                let w = black_box([
                    1 - mode as u32,
                    1,
                    key.index,
                    key.generation,
                    if mode == 0 { u32::MAX } else { 0 },
                ]);
                let parent = NodeKey {
                    index: w[2],
                    generation: w[3],
                };
                match (w[0], w[1], w[4]) {
                    (1, 1, u32::MAX) => BoxChildren::new(parent),
                    (0, 1, 0) => BoxChildren::measured(parent),
                    _ => unreachable!(),
                }
            }
            _ => {
                let cursor = f_children(&frames[mode], key).unwrap();
                raw += black_box(cursor).has_raw_text(tree, key) as u64;
                continue;
            }
        };
        raw += black_box(walk).has_raw_text(tree, key) as u64;
    }
    assert_eq!(raw, 16384);
    (
        raw,
        if arm < 2 {
            size_of::<Open>()
        } else {
            size_of::<u8>()
        },
    )
}

fn main() {
    let input: Vec<_> = (0..24)
        .map(|i| {
            let mut row = [0; 17];
            row[0] = ((i + 1) << 32) | i;
            row[1] = (-13i32 as u32) as u64;
            row[2] = i;
            row[3] = i % 5;
            row[4] = i % 2;
            row[5] = i % 2;
            row[6..10].copy_from_slice(&[91, 44, i % 12, (i + 1) % 12]);
            row[10] = (i / 2) % 2;
            row[11..].copy_from_slice(&[i, 3, 55, 7, i % 5, (i + 1) % 2]);
            let e = pending_entry(&row);
            assert_eq!(words(e), pending_words(e));
            assert_eq!(pending_entry(&pending_words(e)), e);
            e
        })
        .collect();
    let mut probe = PendingEntries::default();
    let mut output = input.iter();
    for chunk in input.chunks(8) {
        for &e in chunk {
            probe.put(e)
        }
        if probe.len() == 16 {
            for _ in 0..8 {
                let next = probe.get();
                assert_eq!(Some(&next), output.next());
            }
        }
    }
    for e in output {
        assert_eq!(&probe.get(), e)
    }
    assert!(probe.is_empty());
    let mut tree = SimpleTree::default();
    let parent = tree.insert(None, Default::default());
    tree.set_text(parent, "child".to_owned());
    println!("workload,pair,rust_ns,control_ns,matched_ns,k_ns,checksum,rust_bytes,control_bytes,matched_bytes,k_bytes");
    for name in ["pending", "children"] {
        for round in 0..24 {
            let mut ns = [0; 4];
            let mut bytes = [0; 4];
            let mut results = [0; 4];
            for j in 0..4 {
                let a = (round + j) % 4;
                let t = Instant::now();
                (results[a], bytes[a]) = if name == "children" {
                    children(a, &tree, parent)
                } else {
                    match a {
                        0 | 1 => queue::<VecDeque<OutOfFlow>>(&input, 2048),
                        2 => queue::<Packed>(&input, 2048),
                        _ => queue::<PendingEntries>(&input, 2048),
                    }
                };
                ns[a] = t.elapsed().as_nanos();
            }
            assert!(results.iter().all(|&s| s == results[0]));
            if round >= 4 {
                println!(
                    "{name},{},{},{},{},{},{},{},{},{},{}",
                    round - 4,
                    ns[0],
                    ns[1],
                    ns[2],
                    ns[3],
                    results[0],
                    bytes[0],
                    bytes[1],
                    bytes[2],
                    bytes[3]
                );
            }
        }
    }
}
