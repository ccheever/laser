// The compiler-generated Rust wrappers call the same K library as the adapter.
#[link(name = "engine", kind = "static")]
unsafe extern "C" {}
#[allow(dead_code)]
mod k {
    include!(concat!(env!("S"), "/abi/engine.rs"));
}

#[derive(Default)]
struct Stats {
    tested: u64,
    libm_differences: u64,
    different: u64,
    max_ulp: u64,
    nan_class: u64,
}
impl Stats {
    fn check(&mut self, name: &str, input: &[u64], words: [u64; 3], width: u32) {
        let sign = 1u64 << (width - 1);
        let inf = if width == 32 {
            0x7f800000
        } else {
            0x7ff0000000000000
        };
        let class = |w: u64| w & (sign - 1) > inf;
        let equal = |a, b| a == b || (class(a) && class(b));
        let [got, want, host] = words;
        self.libm_differences += u64::from(!equal(got, want));
        assert!(
            self.libm_differences == 0,
            "{name}({input:x?}): K {got:x} libm {want:x}"
        );
        self.tested += 1;
        if !equal(host, want) {
            self.different += 1;
            if class(host) || class(want) {
                self.nan_class += 1;
            } else {
                let rank = |w: u64| {
                    if w & sign == 0 {
                        w | sign
                    } else {
                        !w & (sign - 1)
                    }
                };
                self.max_ulp = self.max_ulp.max(rank(host).abs_diff(rank(want)));
            }
        }
    }
}
fn rng(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
fn main() {
    let mut seed = 0x35bf02d978f03429;
    let mut stats = std::collections::BTreeMap::<&str, Stats>::new();
    let edges = [
        0u32, 0x80000000, 1, 0x807fffff, 0x00800000, 0x3f800000, 0x7f7fffff, 0x7f800000,
        0xff800000, 0x7fc01234, 0xe303c97a, 0x3b008080, 0x3f010101,
    ];
    for i in 0..200_000 {
        let a = edges
            .get(i)
            .copied()
            .unwrap_or_else(|| rng(&mut seed) as u32);
        let b = rng(&mut seed) as u32;
        let c = rng(&mut seed) as u32;
        let [x, y, z] = [a, b, c].map(f32::from_bits);
        let turn = k::cp_turn(a).unwrap();
        let (sin, cos) = libm::sincosf(x);
        let (ss, cc) = x.sin_cos();
        for (name, got, want, host) in [
            ("sinf", turn as u32, sin, ss),
            ("cosf", (turn >> 32) as u32, cos, cc),
            ("sqrtf", k::base_sqrtf(a).unwrap(), libm::sqrtf(x), x.sqrt()),
            (
                "fmaf",
                k::base_fmaf(a, b, c).unwrap(),
                libm::fmaf(x, y, z),
                x.mul_add(y, z),
            ),
        ] {
            stats.entry(name).or_default().check(
                name,
                &[a as u64, b as u64, c as u64],
                [got as u64, want.to_bits() as u64, host.to_bits() as u64],
                32,
            );
        }
        let (u, v) = match i {
            0 => (
                5.214769349568049e22f32 as f64 - 3187865.5,
                5.491882590039597e22f32 as f64 - 4620071.0,
            ),
            1..=15 => (x as f64, y as f64),
            _ => {
                let mut large = || {
                    f32::from_bits(
                        ((191 + (rng(&mut seed) % 64) as u32) << 23)
                            | (rng(&mut seed) as u32 & 0x807fffff),
                    ) as f64
                };
                (large() - large(), large() - large())
            }
        };
        let ua = u.to_bits();
        let va = v.to_bits();
        let r = f64::from_bits(rng(&mut seed));
        let size = f64::from(1 + b % 65536);
        let rem = libm::fmod(r, size);
        for (name, got, want, host, args) in [
            (
                "hypot",
                k::base_hypot(ua, va).unwrap(),
                libm::hypot(u, v),
                u.hypot(v),
                [ua, va],
            ),
            (
                "sqrt",
                k::base_sqrt(r.to_bits()).unwrap(),
                libm::sqrt(r),
                r.sqrt(),
                [r.to_bits(), 0],
            ),
            (
                "rem_euclid",
                k::base_rem_euclid(r.to_bits(), size.to_bits()).unwrap(),
                if rem < 0. { rem + size } else { rem },
                r.rem_euclid(size),
                [r.to_bits(), size.to_bits()],
            ),
        ] {
            stats.entry(name).or_default().check(
                name,
                &args,
                [got, want.to_bits(), host.to_bits()],
                64,
            );
        }
    }
    for (name, s) in stats {
        println!(
            "{name} {} {} {} {} {}",
            s.tested, s.libm_differences, s.different, s.max_ulp, s.nan_class
        );
    }
    let mut checked = 0;
    let mut dst = [0; 32];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = c.to_string();
        let n = k::cp_label(32, 0, s.as_bytes(), &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{s:?}").as_bytes(), "U+{:04x}", c as u32);
        checked += 1;
    }
    println!("unicode {checked}");
}
