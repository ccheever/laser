include!("original.rs");
struct State(u64);
impl State {
    fn maxTotalThreadsPerThreadgroup(&self) -> u64 {
        self.0
    }
}
struct Count(u64);
impl Count {
    fn bind_group_lookups(&mut self, n: u64) {
        self.0 += n
    }
}
type Bound = ();
struct Resources([Box<[(u32, Bound)]>; 4], [Box<u32>; 4]);
impl Resources {
    fn group(&self, n: u32) -> &Box<[(u32, Bound)]> {
        &self.0[n as usize]
    }
    fn buffer(&self, n: u32) -> &Box<u32> {
        &self.1[n as usize]
    }
}
struct Handle {
    index: u32,
}
enum Command {
    SetPipeline(Handle),
    SetGroup(u32, Handle),
    SetVertex(u32, Handle, u64, u64),
    Flush,
}
fn size_traces() {
    for (stage, vertex) in [(stock_compute as fn(&mut [u64; 31], &mut bool, bool, u8, u64, u32, bool) -> bool, false),
                            (stock_render, true)] {
        let mut lengths = [0; 31];
        let mut valid = false;
        // Each trace starts in a fresh 32-observation replay batch.
        for block in 0..4 {
            let available = block != 1;
            let update = if vertex && block % 2 == 0 { 2 } else { 1 };
            for (pipeline, kind, slot, bytes) in [
                (true, 0, 0, 0),
                (false, 1, 0, 0),
                (false, update, 30, u64::MAX),
                (false, update, 30, u64::MAX),
                (false, 1, 15, 1 << 32),
                (false, 0, 15, 1),
                (false, update, 30, 0),
                (false, 1, 0, 17),
            ] {
                let issued = stage(&mut lengths, &mut valid, pipeline, slot, bytes, kind, available);
                println!("gm_test_sizes(edit stage: stage.as_mut_slice(), pipeline: {pipeline}, buffer: {}, slot: {slot}, bytes: {bytes}, available: {available}, issued: {issued}, valid: {valid}, a: {}, b: {}, c: {})",
                         kind != 0, lengths[0], lengths[15], lengths[30]);
            }
        }
    }
}

fn main() {
    size_traces();
    let r = Resources(
        std::array::from_fn(|_| vec![(1, ())].into()),
        std::array::from_fn(|i| Box::new(i as u32)),
    );
    for compute in [true, false] {
        for (slot, v) in [(0, 0), (1, 2), (7, 15)] {
            use Command::*;
            let h = |index| Handle { index };
            let change = |i, o, n| {
                if compute {
                    SetGroup(slot, h(i))
                } else {
                    SetVertex(v, h(i), o, n)
                }
            };
            let commands = [
                SetPipeline(h(0)),
                SetPipeline(h(0)),
                SetGroup(slot, h(0)),
                change(0, 0, 0),
                Flush,
                SetGroup(slot, h(0)),
                change(0, 0, 0),
                Flush,
                SetGroup((slot + 1) % 8, h(0)),
                SetGroup(slot, h(0)),
                change(0, 1, 0),
                Flush,
                SetGroup(slot, h(1)),
                change(1, 1, 4),
                SetPipeline(h(u32::MAX)),
                Flush,
                SetPipeline(h(0)),
                Flush,
                change(1, 2, 4),
                Flush,
                change(1, 2, 4),
                Flush,
                change(1, 2, 5),
                Flush,
                SetGroup(slot, h(2)),
                SetGroup((slot + 2) % 8, h(3)),
                Flush,
                change(1, 2, 5),
                change(1, 5, 2),
                Flush,
                SetPipeline(h(1)),
                Flush,
            ];
            let log = if compute {
                traceCompute(&commands, &r)
            } else {
                trace(&commands, &r)
            };
            let mut g = [None; 8];
            let mut b = [None; 16];
            for (cmd, expected) in commands.iter().zip(log) {
                let (event, s, index, same, o, n) = match cmd {
                    SetPipeline(h) => (0, 0, h.index, false, 0, 0),
                    SetGroup(i, h) => (
                        1,
                        *i,
                        h.index,
                        g[*i as usize].replace(h.index) == Some(h.index),
                        0,
                        0,
                    ),
                    SetVertex(i, h, o, n) => (
                        3,
                        *i,
                        h.index,
                        b[*i as usize].replace(h.index) == Some(h.index),
                        *o,
                        *n,
                    ),
                    Flush => (4, 0, 0, false, 0, 0),
                };
                println!(
                    "gm_test_event(edit s: cache.as_mut_slice(), event: {event}, slot: {s}, id: {index}, same: {same}, offset: {o}, size: {n}, expected: {expected})"
                );
            }
        }
    }
    for (x, y, z, cap) in [
        (2323823089, 3969050863, 2, u64::MAX - 1),
        (u32::MAX, u32::MAX, 1, u64::MAX),
        (u32::MAX, 1, u32::MAX, u64::MAX),
        (1 << 31, 1 << 31, 4, u64::MAX),
        (65536, 65536, u32::MAX, u64::MAX),
        (65536, 65537, u32::MAX, u64::MAX),
        (65537, 65535, u32::MAX, u64::MAX),
        (u32::MAX, 2, 2, u64::MAX),
        (1, 1, 1, 0),
        (0, 4, 3, 100),
        (1, 1, 0, 5),
        (4, 0, 8, 0),
        (4, 5, 6, 119),
        (4, 5, 6, 120),
        (4, 5, 6, 121),
        (u32::MAX, u32::MAX, u32::MAX, u64::MAX),
        (u32::MAX, u32::MAX, 2, u64::MAX - 1),
    ] {
        let (total, ok) = threads(x, y, z, State(cap));
        println!("gm_test_threads(x: {x}, y: {y}, z: {z}, cap: {cap}, total: {total}, ok: {ok})")
    }
}
