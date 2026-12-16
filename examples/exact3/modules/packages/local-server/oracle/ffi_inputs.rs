struct Rng(u64);
impl Rng {
    fn draw(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.draw() % a.len()]
    }
}
// The same pure stream feeds the direct comparison and both ABI builds.
// Keep the original million intact. Cover the review cases first.
fn ffi_inputs() -> impl Iterator<Item = (bool, i32, i32, i64)> {
    let mut rng = Rng(0xaa554433);
    let edges = [
        (true, 7, 7, (1i64 << 40) + 1),
        (true, 7, 6, 1i64 << 40),
        (true, 6, 7, (1i64 << 40) - 1),
        (true, 7, 8, i64::MAX),
        (true, 8, 7, i64::MIN),
        (false, 7, 7, i64::MAX),
        (true, 0, -1, -1),
        (true, 0, 65536, 0),
        (true, 255, 65535, 1),
    ];
    edges.into_iter().chain((0..1_000_000).map(move |i| {
        let live = i % 5 != 0;
        let raw = rng.draw();
        let host = match i % 8 {
            0 => -1, 1 => 256, 2 => 255, 3 => 3, 4 | 5 => 0,
            6 => i32::MIN, _ => 3 + (raw % 253) as i32,
        };
        let port = match i % 8 {
            4 => -1, 5 => 65536, _ => i32::from(raw as u16),
        };
        let id = rng.draw() as i64;
        (live, host, port, id)
    }))
}
