mod oracle {
    use std::collections::BTreeMap;
    include!("original.rs");
    trait MTLBuffer {}
    struct Obj<T: ?Sized>(usize, usize, std::marker::PhantomData<T>);
    impl<T: ?Sized> Clone for Obj<T> {
        fn clone(&self) -> Self {
            Self(self.0, self.1, std::marker::PhantomData)
        }
    }
    impl<T: ?Sized> Obj<T> {
        fn length(&self) -> usize {
            self.0
        }
    }
    struct Rect {
        height: u32,
    }
    fn buffer(len: usize, id: usize) -> Obj<dyn MTLBuffer> {
        Obj(len, id, std::marker::PhantomData)
    }
    fn shared(_: &(), len: usize) -> Result<Obj<dyn MTLBuffer>, String> {
        Ok(buffer(len, 80))
    }
    struct Counters;
    impl Counters {
        fn staging_allocations(&mut self, _: usize) {}
    }
    struct MetalDevice {
        belt: Belt,
        count: Counters,
        raw: (),
    }
    #[derive(Default)]
    struct Transfers {
        chunks: Vec<Chunk>,
        cursor: usize,
        borrowed: BTreeMap<usize, usize>,
    }
    fn chunk(n: usize, id: usize) -> Chunk {
        Chunk {
            requested: n,
            buffer: buffer(n, id),
        }
    }
    pub fn run() {
        for (len, alignment, cursor, cap) in [
            (0, 4, 0, 0),
            (1, 4, 0, 0),
            (1, 4, 0, 1),
            (1, 4, 1, 4),
            (1, 4, 1, 5),
            (9, 256, 256, 265),
            (9, 256, 257, 520),
            (9, 256, 257, 521),
            (CHUNK - 1, 4, 1, 0),
            (CHUNK, 256, 0, 0),
            (CHUNK + 1, 4, 0, 0),
            (RUN, 256, 0, CHUNK),
        ] {
            for (free, used) in [(0, 0), (1, 0), (1, 1), (2, 0), (2, 1), (2, 2)] {
                let mut t = Transfers::default();
                t.cursor = cursor;
                if cap > 0 {
                    t.chunks.push(chunk(cap, 70))
                }
                let key = len.max(CHUNK);
                t.borrowed.insert(key, used);
                let mut d = MetalDevice {
                    belt: Belt::default(),
                    count: Counters,
                    raw: (),
                };
                d.belt.0.insert(
                    key,
                    Bucket {
                        quota: 9,
                        free: (0..free).map(|i| chunk(key, i)).collect(),
                    },
                );
                let (b, at) = t.reserve(&mut d, len, alignment).unwrap();
                let (a, pos) = match b.1 {
                    70 => (0, 0),
                    80 => (3, 0),
                    i => (2, i),
                };
                println!(
                    "gm_test_reserve(len: {len}, align: {alignment}, cursor: {cursor}, cap: {cap}, free: {free}, used: {used}, a: {a}, key: {}, at: {at}, next: {}, after: {}, pos: {pos})",
                    b.0, t.cursor, t.borrowed[&key]
                );
            }
        }
        for n in [0, 1, 2, 3] {
            for free in [0, 1, 2, 3, 4, 6, 8, 9, 10] {
                for used in 0..=free.min(n) {
                    let mut b = Belt::default();
                    b.0.insert(
                        CHUNK,
                        Bucket {
                            quota: 30,
                            free: (0..free).map(|i| chunk(CHUNK, i)).collect(),
                        },
                    );
                    let mut t = Transfers::default();
                    t.borrowed.insert(CHUNK, used);
                    t.chunks = (0..n).map(|i| chunk(CHUNK, i)).collect();
                    t.chunks.push(chunk(RUN, 0));
                    b.submitted(&mut t);
                    let (held, quota) = b.0.get(&CHUNK).map_or((0, 0), |p| (p.free.len(), p.quota));
                    b.recycle(vec![chunk(CHUNK, 99)]);
                    let after = b.0.get(&CHUNK).map_or(0, |p| p.free.len());
                    println!(
                        "gm_test_budget(n: {n}, free: {free}, used: {used}, held: {held}, quota: {quota}, after: {after})"
                    );
                }
            }
        }
        for row in [1, 255, 256, 257, 512, 1024, 1048576, 2097152, 2097153] {
            for (block, height) in [(1, 1), (1, 3), (4, 11), (8, 15), (4, 28), (1, 8)] {
                let rows = (height + block - 1) / block;
                let mut first = 0;
                for [p, n, bytes, y, h] in runs(row, block, Rect { height }, rows as usize) {
                    println!(
                        "gm_test_run(row: {row}, block: {block}, height: {height}, rows: {rows}, first: {first}, p: {p}, n: {n}, bytes: {bytes}, y: {y}, h: {h})"
                    );
                    first += n;
                }
            }
        }
    }
}
fn main() {
    oracle::run()
}
