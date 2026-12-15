// Shared by the generators in oracle/generated/: generated.sh appends every
// file here to native_chain_tests.rs, in the order it lists them, so all of
// them build their inputs with the crate's own test helpers and checksums.
//
// Seeded native images, read by the Rust reader and by K in one process.
// Appended to native_chain_tests.rs by oracle/generated.sh, so it builds its
// inputs with the crate's own test helpers and checksums; every answer is
// compared whole (AUDIT findings 1, 4 and 8; WORKAROUNDS R11).
//
// Each image is a sound store, built from parts, value files, overflow lists,
// part tables of one or two levels, roots, heads and a log of commits, and
// then edited: a field rewritten under resealed checksums, a byte flipped with
// no reseal, a file cut or dropped. The same image is read through
// read_native, read_native_synced, native_head, read_native_moving and
// native_log_end on each side.

struct GRng(u64);
impl GRng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len() as u64) as usize]
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

fn g_outcome(o: &Outcome) -> String {
    match o {
        Outcome::Store(s) => format!("Store({} rows, last {}, epoch {}, runs {:?}, logs {:?})", s.rows.len(), s.last_commit, s.epoch, s.runs, s.logs),
        other => format!("{other:?}"),
    }
}

fn g_k<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| format!("{s}"))).unwrap_or_default()
    })
}

fn g_crc(b: &[u8], poly: u32) -> u32 {
    !b.iter().fold(!0u32, |a, &x| (0..8).fold(a ^ x as u32, |v, _| (v >> 1) ^ if v & 1 == 1 { poly } else { 0 }))
}
