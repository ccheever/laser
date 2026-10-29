//! Deterministic in-memory fixture; no external artifacts for tests.
use crate::{Buffer, Buffers, Q4Block, f16_to_f32, f32_to_f16};
struct Random(u32);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn half(&mut self) -> f32 {
        f16_to_f32(f32_to_f16(
            ((self.next() % 20001) as i32 - 10000) as f32 / 16384.0,
        ))
    }
    fn weights(&mut self, rows: usize, k: usize) -> Buffer {
        Buffer::Q4B32(
            (0..rows * (k / 32))
                .map(|_| {
                    let scale = (0.002 + (self.next() % 10001) as f32 / 10001.0 * 0.003)
                        * if k == 8192 { 0.5 } else { 1.0 };
                    Q4Block {
                        scale: f32_to_f16(scale),
                        qs: std::array::from_fn(|_| self.next() as u8),
                    }
                })
                .collect(),
        )
    }
}
pub(crate) fn inputs() -> Buffers {
    let mut r = Random(0xcafef00d);
    let mut b = Buffers::new();
    for (name, rows, k) in [
        ("qkv", 3072, 2048),
        ("o", 2048, 2048),
        ("gu", 16384, 2048),
        ("down", 2048, 8192),
    ] {
        b.insert(name.into(), r.weights(rows, k));
    }
    let (mut x, mut g1, mut g2) = (vec![], vec![], vec![]);
    for _ in 0..2048 {
        x.push(r.half());
        g1.push(f16_to_f32(f32_to_f16(1.0 + 0.2 * r.half())));
        g2.push(f16_to_f32(f32_to_f16(1.0 + 0.2 * r.half())));
    }
    let (mut kc, mut vc) = (vec![], vec![]);
    for _ in 0..8 * 1024 * 64 {
        kc.push(f32_to_f16(r.half()));
        vc.push(f32_to_f16(r.half()));
    }
    let mut trig = vec![0.0; 64];
    for j in 0..32 {
        let theta = 1023.0 * 10000.0f32.powf(-((2 * j) as f32) / 64.0);
        trig[j] = theta.cos();
        trig[j + 32] = theta.sin();
    }
    b.extend([
        ("x".into(), Buffer::F32(x)),
        ("g1".into(), Buffer::F32(g1)),
        ("g2".into(), Buffer::F32(g2)),
        ("kc".into(), Buffer::F16(kc)),
        ("vc".into(), Buffer::F16(vc)),
        ("trig".into(), Buffer::F32(trig)),
    ]);
    b
}
