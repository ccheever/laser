// The stock engine supplies both the decoded result and the canonical
// encoding. K decodes the original bytes, including redundant map keys.
use exact_core_engine::NavSnapshot;
use exact_plan::Plan;
include!("adapter/fields.rs");
include!("adapter/segments.rs");
mod k {
    include!(env!("WINDOW_BINDINGS"));
}

struct Rng(u64);
impl Rng {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn count(&mut self, dst: &mut Vec<u8>, max: u32) -> u32 {
        let n = self.roll() as u32 % max;
        dst.extend(n.to_le_bytes());
        n
    }
    fn string(&mut self, dst: &mut Vec<u8>) {
        let word = match self.roll() % 16 {
            0..=2 => "",
            3..=4 => "a",
            5..=6 => "é",
            7 => "e\u{301}",
            8 => "\0\r\n\t",
            9 => "\u{10ffff}",
            10 => "☀🌧",
            11 => "/a/../?💬#ß",
            12 => "\u{7f}\u{80}\u{800}",
            _ => &format!("{:x}", self.roll()),
        };
        dst.extend((word.len() as u32).to_le_bytes());
        dst.extend(word.as_bytes());
    }
    fn build(&mut self, dst: &mut Vec<u8>, i: usize) {
        dst.clear();
        dst.extend(b"EXNV");
        dst.extend((self.roll() as u32).to_le_bytes());
        dst.extend(self.roll().to_le_bytes());
        dst.extend(self.roll().to_le_bytes());
        if i % 8192 == 0 {
            dst.extend(65536u32.to_le_bytes());
            dst.resize(dst.len() + 65536, b'x');
        } else {
            self.string(dst);
        }
        dst.extend(self.roll().to_le_bytes());
        for _ in 0..self.count(dst, 4) {
            self.string(dst);
            for _ in 0..self.count(dst, 3) {
                dst.extend(self.roll().to_le_bytes());
                for _ in 0..4 {
                    self.string(dst);
                }
                for _ in 0..self.count(dst, 7) {
                    self.string(dst);
                    self.string(dst);
                }
            }
        }
    }
}

fn compare(b: &[u8], i: usize, counts: &mut [usize; 7]) {
    let mut rows = vec![0; b.len() / 4];
    let actual =
        k::ce_nav_snapshot_decode(b, &mut rows).unwrap_or_else(|e| panic!("{i} {b:02x?} {e:?}"));
    let err = actual >> 32;
    let segmented = segmented_decode(b);
    assert_eq!(
        segmented.as_ref().err().copied().unwrap_or(0) as u64,
        err,
        "{i} {b:02x?}"
    );
    if let Ok(loans) = segmented {
        assert_eq!(loans.len(), actual as usize, "{i} {b:02x?}");
        for ((v, bytes), &row) in loans.into_iter().zip(&rows) {
            if v != row || !bytes.is_empty() {
                let offset = row as u32 as usize;
                assert_eq!(v, row >> 32, "{i} {b:02x?}");
                assert_eq!(bytes, &b[offset..offset + v as usize], "{i} {b:02x?}");
            }
        }
    }
    match NavSnapshot::decode(b) {
        Ok(nav) => {
            assert_eq!(err, 0, "case {i} {b:02x?}");
            let want = nav.encode().unwrap();
            let mut dst = vec![0; want.len()];
            let n = k::ce_nav_snapshot_encode(&rows[..actual as usize], b, &mut dst).unwrap();
            assert_eq!(n, want.len() as u64, "case {i} {b:02x?}");
            assert_eq!(dst, want, "case {i} {b:02x?}");
            let fields = Fields::snapshot(&nav);
            assert_eq!(fields.segmented_encode(), want, "{i} {b:02x?}");
            dst.fill(0);
            let n = k::ce_nav_snapshot_encode(&fields.rows, &fields.text, &mut dst).unwrap();
            assert_eq!(n, want.len() as u64, "encode {i} {b:02x?}");
            assert_eq!(dst, want, "encode {i} {b:02x?}");
        }
        Err(want) => {
            let names = [
                "success",
                "rows",
                "overflow",
                "invalid nav snapshot magic",
                "truncated nav snapshot",
                "invalid utf-8 in nav snapshot",
                "trailing bytes in nav snapshot",
            ];
            assert_eq!(want, names[err as usize], "case {i} {b:02x?}");
            assert_eq!(actual as u32, 0);
        }
    }
    counts[err as usize] += 1;
}

fn main() {
    let mut rng = Rng(1212);
    let mut b = Vec::new();
    let mut counts = [0; 7];
    for i in 0..1_000_000 {
        rng.build(&mut b, i);
        compare(&b, 2 * i, &mut counts);
        let cut = rng.roll() as usize % b.len();
        match i % 10 {
            0 => b[0] = (i / 10) as u8,
            1 | 2 => b.truncate(cut),
            3 => b.push(rng.roll() as u8),
            4 => b[24..28].copy_from_slice(&u32::MAX.to_le_bytes()),
            5 => {
                b[24..28].copy_from_slice(&1u32.to_le_bytes());
                b[28] = 0xff;
            }
            6 => b[cut] = (i / 10) as u8,
            7 => {
                let at = 36 + u32::from_le_bytes(b[24..28].try_into().unwrap()) as usize;
                b[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
            }
            8 => b[cut] ^= 128,
            _ => b[cut..].fill(0xff),
        }
        compare(&b, 2 * i + 1, &mut counts);
    }
    assert!(counts[0] >= 1_000_000 && counts[3..].iter().all(|n| *n > 0));
    println!("{counts:?}");
}
