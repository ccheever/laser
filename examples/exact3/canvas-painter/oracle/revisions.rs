// Compare a standalone definition against the unmodified Rust module.
// Only linear [0,1] samples are needed here, so no platform math enters.
include!(concat!(env!("R"), "/canvas-painter/src/gradient.rs"));

#[link(name = "engine", kind = "static")]
unsafe extern "C" {}
#[allow(dead_code)]
mod k {
    include!(concat!(env!("S"), "/abi/engine.rs"));
}
#[allow(dead_code)]
mod float_inputs;
use float_inputs::next;

fn main() {
    let seed = 0x7472c11d;
    let mut rng = seed;
    let mut count = [0usize; 4];
    let mut slots = 0;
    for case in 0..100_000 {
        let mut g = Definition::new(Kind::Linear {
            from: [0., 0.],
            to: [1., 0.],
        });
        let mut h = [0; 768];
        let mut q = [0; 15];
        q[0] = 30;
        q[3] = 1f64.to_bits();
        q[7] = q[3];
        q[10] = q[3];
        q[13] = 1f32.to_bits() as u64;
        assert_eq!(k::cp_new(&mut h, 1, 1, false).unwrap(), 0);
        assert_eq!(k::cp_define(&mut h, &q).unwrap(), 0);
        let mut last = 0;
        let mut start = 0;
        let mut len = 0;
        for step in 0..10 {
            let bits = next(&mut rng);
            match step {
                1 | 2 | 3 | 6 => {
                    let offset = [-0., 0., 0.5, 1., 0.5, f64::from_bits(1)][bits as usize % 6];
                    let c = [0, 8, 16, 24].map(|n| ((bits >> n) as u8) as f32 / 255.);
                    last = g.add(offset, c);
                    assert_eq!(
                        k::cp_add_stop(&mut h, offset, &c.map(f32::to_bits)).unwrap(),
                        0
                    );
                    assert_eq!(h[90], last, "key {case} {step}");
                    count[0] += 1;
                }
                8 => {
                    let key = if bits & 1 == 0 {
                        last
                    } else {
                        0.75f64.to_bits()
                    };
                    g.remove(key);
                    k::cp_remove_stop(&mut h, key).unwrap();
                    count[1] += 1;
                }
                _ => (),
            }
            assert_eq!(k::cp_stops(&h, 0).unwrap() as usize, g.count);
            let cached = g.snapshot.is_some();
            let required = g.count * STOP_POINTS;
            let credit = if cached {
                0
            } else if step == 3 {
                required - 1
            } else {
                required
            };
            let mut left = Allowance(credit);
            let answer = g.paint(Matrix::IDENTITY, 1., &mut left);
            let code = k::cp_paint(&mut h, credit as u64).unwrap();
            assert_eq!(h[11], left.0 as u64, "credit {case} {step}");
            let Ok(gradient) = answer else {
                assert_eq!(code, 55, "refusal {case} {step}");
                count[2] += 1;
                continue;
            };
            assert_eq!(code, 0, "paint {case} {step}");
            assert_eq!(&h[92..99], &q[..7]);
            assert_eq!(h[90] == 0, cached, "sharing {case} {step}");
            if cached {
                assert_eq!(h[91], 0);
                count[3] += 1;
            } else {
                start = h[90] as usize;
                len = h[91] as usize;
                assert_eq!(len, 3 * gradient.stops.len());
            }
            let stops = &h[start..start + len];
            for (row, (at, c)) in stops.chunks_exact(3).zip(gradient.stops.iter()) {
                assert_eq!(row[0], at.to_bits(), "stop {case} {step}");
                for i in 0..4 {
                    assert_eq!(
                        (row[1 + i / 2] >> (32 * (i % 2))) as u32,
                        c[i].to_bits(),
                        "channel {case} {step}"
                    );
                }
            }
            let mut out = [0; 4];
            k::cp_sample_gradient(&q, stops, 0, 0, true, &mut out).unwrap();
            assert_eq!(
                out,
                gradient.sample(0, 0).map(f32::to_bits),
                "sample {case} {step}"
            );
            slots += 1;
        }
    }
    let [adds, removes, errors, reused] = count;
    println!("{seed:x} {adds} {removes} {errors} {reused} {slots}");
}
