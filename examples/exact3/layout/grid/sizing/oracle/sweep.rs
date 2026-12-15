// Built with the original grid module and the adapter in separate namespaces.
// Both functions receive fresh tracks made from exactly the same descriptors.
use super::{
    candidate, sizing,
    style::ContentAlign,
    tracks::{Breadth, Track, ONE_FR},
};
use exact_layout::LayoutUnit;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn weight(&mut self) -> i128 {
        let n = self.next();
        let k = (n >> 9) as i128;
        match n % 20 {
            0..=2 => i128::MAX,
            3 => i128::MIN,
            4 => i128::MAX - k,
            5 => i128::MIN + k,
            6 => 0,
            7 => 1,
            8 => -1,
            9 => -ONE_FR * (1 + k % 5),
            10 => ONE_FR + k % 3 - 1,
            11 => ONE_FR / 3,
            12 => (1i128 << (k % 127)) + k % 3 - 1,
            13 => (k % 8) * ONE_FR,
            14 => {
                (f64::from(f32::from_bits((self.next() as u32) & 0x7fff_ffff)) * ONE_FR as f64)
                    as i128
            }
            15..=16 => i128::MAX / (2 + k % 256) + k % 3 - 1,
            _ => ((self.next() as i128) << 64) | self.next() as i128,
        }
    }

    fn unit(&mut self) -> i32 {
        let v = self.next();
        match v % 16 {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => -1,
            3..=4 => 0,
            5..=6 => 1,
            7 => v as i32,
            _ => ((v >> 8) % 512) as i32,
        }
    }
}

fn tracks(input: &[(i128, i32, bool)]) -> Vec<Track> {
    input
        .iter()
        .map(|&(w, b, frozen)| {
            let mut t = Track::collapsed();
            t.collapsed = false;
            t.min = Breadth::Auto;
            t.max = Breadth::Flex(w);
            t.limit = None;
            t.base = LayoutUnit::from_raw(b);
            t.fr_frozen = frozen;
            t
        })
        .collect()
}

fn row(t: &Track) -> (i32, i64, bool, bool) {
    (t.base.raw(), t.start, t.fr_frozen, t.collapsed)
}

pub fn run() {
    use ContentAlign::*;
    let seed = 0x6a09e667f3bcc909;
    let mut rng = Rng(seed);
    let mut cases = 0;
    let mut total = 0;
    let mut max = 0;
    let mut min = 0;
    let mut frozen = 0;
    let raw = LayoutUnit::from_raw;
    let mut input = Vec::with_capacity(8);
    for id in 0..1_000_000 {
        input.clear();
        let n = 1 + rng.next() % 8;
        for i in 0..n {
            let mut w = rng.weight();
            if i == 0 && w <= 0 {
                w = i128::MAX;
            }
            max += usize::from(w == i128::MAX);
            min += usize::from(w == i128::MIN);
            input.push((w, rng.unit(), rng.next() & 1 != 0));
        }
        let gap = if id % 2 == 0 { 0 } else { rng.unit() };
        let basis = if id % 3 == 0 {
            rng.unit()
        } else {
            (1 + rng.next() % 10000) as i32
        };
        let align =
            [Start, End, Center, Between, Around, Evenly, Stretch][(rng.next() % 7) as usize];
        let mut reference = tracks(&input);
        let mut actual = tracks(&input);
        let r = sizing::finalize_simple_tracks(
            &mut reference,
            raw(gap),
            Some(raw(basis)),
            raw(0),
            raw(i32::MAX),
            align,
        );
        let k = candidate::finalize_simple_tracks(
            &mut actual,
            raw(gap),
            Some(raw(basis)),
            raw(0),
            raw(i32::MAX),
            align,
        );
        if r != k || reference.iter().map(row).ne(actual.iter().map(row)) {
            panic!(
                "case {id}, {input:?}, gap {gap}, basis {basis}, align {}\nRust {} {:?}\nK {} {:?}",
                align as u32,
                r.raw(),
                reference.iter().map(row).collect::<Vec<_>>(),
                k.raw(),
                actual.iter().map(row).collect::<Vec<_>>()
            );
        }
        frozen += actual.iter().filter(|t| t.fr_frozen).count();
        total += actual.len();
        cases += 1;
    }
    println!("{{\"seed\":\"{seed:x}\",\"cases\":{cases},\"tracks\":{total},\"max_weights\":{max},\"min_weights\":{min},\"frozen\":{frozen}}}");
}
