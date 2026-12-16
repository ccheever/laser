include!("wire_reference.inc");
use laser_style as k;
struct Gen(u64);
impl Gen {
    fn n(&mut self, b: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % b
    }
    fn byte(&mut self) -> u8 {
        self.n(256) as u8
    }
    fn prefix(&mut self, b: &[u8]) -> usize {
        match self.n(4) {
            0 => self.n(b.len() + 1),
            1 => b.len().saturating_sub(1),
            _ => b.len(),
        }
    }
    fn curve(&mut self) -> Vec<u8> {
        let tag = if self.n(4) == 0 {
            self.byte()
        } else {
            self.n(9) as u8
        };
        let mut b = vec![tag];
        match tag {
            5 | 7 => {
                for _ in 0..if tag == 5 { 16 } else { 12 } {
                    b.push(self.byte())
                }
            }
            6 => b.extend([self.byte(), self.byte(), self.n(6) as u8]),
            8 => {
                let n = [0, 1, 2, 3, 63, 64, 65, 255][self.n(8)];
                b.push(n);
                for _ in 0..n.min(64) as usize * 8 {
                    b.push(self.byte())
                }
            }
            _ => {}
        }
        b
    }
    fn motion(&mut self, m: u32, curve: &[u8]) -> Vec<u8> {
        let mut tail = vec![self.n(5) as u8, self.n(5) as u8, self.byte(), 1];
        tail.extend([0; 4]);
        let extra = self.n(4);
        tail.push(if extra == 3 { 2 } else { (extra == 1) as u8 });
        if extra == 1 {
            tail.extend(self.curve())
        }
        let value = self.n(28) as u8;
        tail.extend([1, value]);
        let size = Property::from_wire(value).map_or(1, |p| p.components());
        for _ in 0..size * 4 {
            tail.push(self.byte())
        }
        tail.push(self.n(3) as u8);
        tail.extend([0; 16]);
        let mut b = motion_bytes(m, self.n(32) as u8, curve, &tail);
        match self.n(10) {
            0 => b[0] = self.byte(),
            1 => b[0] = 0,
            2 => {
                b[0] = 2;
                let copy = b[1..].to_vec();
                b.extend(copy)
            }
            3 => {
                let at = self.n(b.len());
                b[at] = self.byte()
            }
            4 if m == 1 => b[5] = 255,
            5 if m == 1 => b[4] = 1,
            _ => {}
        }
        b
    }
}
fn main() {
    style::link_segments();
    let mut g = Gen(8749237);
    let mut counts = [0u64; 15];
    let total = 1_000_000usize;
    let mut buf = [0u8; 68];
    for i in 0..total {
        for v in &mut buf {
            *v = g.byte()
        }
        for op in 0..12u32 {
            let mut b = buf;
            let id = if g.n(2) == 0 {
                [0, 1, 2, 4, 5, 22][g.n(6)]
            } else {
                g.byte() as u32
            };
            let auto = g.n(2) == 1;
            let mut n = g.n(13);
            match op {
                0..=3 => n = g.n((2 << op) + 1),
                4..=6 => {
                    if g.n(4) != 0 {
                        b[0] = g.n(if op == 5 { 30 } else { 4 }) as u8
                    }
                    if g.n(3) == 0 {
                        b[1..5].copy_from_slice(
                            &[0u32, 0x80000000, 0x7f800000, 0xffc0abcd, 1][g.n(5)].to_le_bytes(),
                        )
                    }
                    if op == 5 && b[0] == 24 {
                        b[1] |= 1
                    }
                    if g.n(2) == 0 {
                        b[5] = g.n(17) as u8;
                        b[6] = g.n(17) as u8
                    }
                }
                8 => n = g.n(65),
                9 => {
                    let size = g.n(64);
                    n = 4 + size;
                    if g.n(3) == 0 {
                        for byte in &mut b[4..n] {
                            *byte &= 127
                        }
                    }
                    let stated = match g.n(8) {
                        0 => 16777216,
                        1 => 16777217,
                        2 => g.n(68) as u32,
                        _ => size as u32,
                    };
                    b[..4].copy_from_slice(&stated.to_le_bytes());
                    if g.n(5) == 0 {
                        n = g.n(4)
                    }
                }
                10 | 11 => {
                    let h = (op - 10) as usize;
                    if h == 1 && g.n(4) != 0 {
                        b[0] = g.n(2) as u8
                    }
                    if g.n(4) != 0 {
                        b[h] = g.n(8) as u8
                    }
                    if matches!(b[h], 3 | 4 | 6) {
                        b[h + 1..h + 5].copy_from_slice(&1u32.to_le_bytes());
                        b[h + 5] = 255
                    }
                }
                _ => {}
            }
            let s = &b[..n];
            let (code, expected, encoded) = read(op, id, auto, s);
            let mut d = [0; 7];
            let r = k::ks_wire_decode(op, id, auto, true, s, &mut d).unwrap();
            if r != code
                || d[..2] != expected[..2]
                || (r == 0 && d != expected)
                || (matches!(r, 6 | 9 | 10) && d[2] != expected[2])
            {
                panic!("case {i} op {op} row {id} auto {auto} {s:?} Rust {code} {expected:?}, K {r} {d:?}")
            }
            if r == 0 {
                counts[op as usize] += 1;
                if op == 9 {
                    d[3] = d[4]
                }
                let mut dst = [0; 68];
                let mut end =
                    k::ks_wire_encode(op, d[2] as u32, &d[3..], &mut dst).unwrap() as usize;
                if op == 9 {
                    let len = d[4] as usize;
                    dst[end..end + len].copy_from_slice(&s[4..4 + len]);
                    end += len
                }
                assert_eq!(encoded, &dst[..end], "write {i} {op} {s:?}");
            }
        }
        let curve = g.curve();
        for mode in 0..3u32 {
            let b = if mode == 2 {
                curve.clone()
            } else {
                g.motion(mode, &curve)
            };
            let n = g.prefix(&b);
            let s = &b[..n];
            let (code, p, error, bytes) = sequence(mode, s);
            let mut d = [0; 7];
            let mut rows = [0.; 1024];
            let got = k::ks_wire_read_motion(mode, s, &mut d, &mut rows).unwrap();
            assert_eq!(
                (code, p, error),
                (got, d[0], d[1]),
                "sequence {i} {mode} {s:?}"
            );
            if got == 0 {
                let mut encoded = vec![0; bytes.len()];
                let len =
                    k::ks_wire_write_motion(mode, &rows[..d[2] as usize], s, &mut encoded).unwrap();
                assert_eq!(len, bytes.len() as u64, "size {i} {mode} {s:?}");
                assert_eq!(bytes, encoded, "encoded {i} {mode} {s:?}");
            }
            counts[12 + mode as usize] += (got == 0) as u64;
        }
    }
    println!("{total} {counts:?}")
}
