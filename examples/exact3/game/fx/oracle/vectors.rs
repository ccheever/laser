mod seeds;
mod state;
mod wide;
use exact_game_fx::*;
mod content;
#[path = "adapter/fields.rs"]
mod fields;
include!(concat!(env!("TMPDIR"), "/corpus.rs"));
use exact_game_fx::definition::*;
use std::io::{self, Write};
// Ties expose both the unstable permutation and which row exhausts the budget.
fn sort_edges() {
    use exact_game_core::{Entity, Owner};
    let mut bytes = Vec::new();
    for (n, mode) in [
        (31u32, 2u32),
        (32, 2),
        (33, 2),
        (216, 2),
        (217, 2),
        (218, 2),
        (34, 9),
        (35, 9),
        (36, 9),
        (35, 10),
    ] {
        let mut rows: Vec<_> = (0..n)
            .map(|i| {
                let index = match mode {
                    2 => (n - 1 - i) % 6,
                    9 => u32::from(i != n / 2),
                    _ => 1,
                };
                Candidate {
                    owner: Owner::Entity(Entity {
                        index,
                        generation: 0,
                    }),
                    part: 0,
                    slots: i % 10 + 1,
                    rings: i,
                }
            })
            .collect();
        let mask = admit(&mut rows, 25, u32::MAX);
        let mut record = [0u32; 221];
        record[0] = n;
        record[1] = mode;
        record[2] = mask.iter().filter(|x| **x).count() as u32;
        for (out, row) in record[3..].iter_mut().zip(rows) {
            *out = row.rings;
        }
        bytes.extend(record.iter().flat_map(|x| x.to_le_bytes()));
    }
    std::fs::write("sort_edges.bin", bytes).unwrap();
}

fn main() {
    std::fs::write("seed.bin", seeds::cases()).unwrap();
    sort_edges();
    scalar();
    std::fs::write("rounding.bin", wide::rounding()).unwrap();
    std::fs::write("ties.bin", wide::ties()).unwrap();
    content::cases();
    state::histories();
    std::fs::write("wide.bin", wide::cases()).unwrap();
    std::fs::write("regions.bin", wide::regions()).unwrap();
    state::particles();
    state::boundary();
    let mut dst = io::BufWriter::new(io::stdout().lock());
    let mut case = |ticks: u64, phase, period| {
        let hi = (ticks >> 32) as u32;
        let lo = ticks as u32;
        for w in [
            hi,
            lo,
            phase,
            period,
            fx_div(hi, lo, phase, period, false),
            fx_div(hi, lo, phase, period, true),
        ] {
            dst.write_all(&w.to_le_bytes()).unwrap();
        }
    };
    // laws::division_check
    for ticks in [0u64, 1, 50, (1 << 32) + 7, (1 << 40) + 91, u64::MAX] {
        for phase in [0, 1, 128, 255] {
            for period in [1, 3, 256, 921600, (1 << 24) - 1] {
                case(ticks, phase, period);
            }
        }
    }
    let mut n = 0x5ca1ab1eu64;
    for _ in 0..64 {
        n = n.wrapping_mul(6364136223846793005).wrapping_add(1);
        case(n, (n as u32) & 255, 1 + ((n >> 24) as u32 % 0xffffff));
    }
}

fn scalar() {
    use std::fs::write;
    let mut bytes = Vec::new();
    let mut record = |words: &[u32]| {
        for w in words {
            bytes.extend(w.to_le_bytes());
        }
    };
    for d in [0, 1, 16384, 32768, 65535, 65536] {
        for x in [0, 65535, 65536, 0x3fff_ffff, 0x4000_0000, 0xffff_ffff] {
            record(&[x, d, fx_admit(x, d) as u32]);
        }
    }
    write("density.bin", &bytes).unwrap();
    bytes.clear();
    let mut motion = |v: f32, g: f32, d: f32, t: f32| {
        for x in [
            v,
            g,
            d,
            t,
            fx_a(d, t),
            fx_b(d, t),
            fx_motion(0., v, g, d, t),
            fx_velocity(v, g, d, t),
        ] {
            bytes.extend(x.to_le_bytes());
        }
    };
    for d in [0., 1e-6, 0.3, 4.] {
        for t in [0.25, 1., 3.] {
            motion(2., -1.5, d, t);
        }
    }
    for boundary in [0.0625, 1.] {
        for (v, g) in [(2., 0.), (0., 1.)] {
            let age = 3599. / 60.;
            for d in [boundary / age - 1e-8, boundary / age + 1e-8] {
                motion(v, g, d, age);
            }
            for d in [boundary / age, 1. / 512.] {
                let step = (boundary / d * 60. * 256.) as u32;
                for s in step - 8..=step + 8 {
                    motion(v, g, d, s as f32 / (60. * 256.));
                }
            }
            for phase in [0, 128, 255] {
                for d in [boundary / 60., boundary / age] {
                    motion(v, g, d, (3599. + phase as f32 / 256.) / 60.);
                }
            }
        }
    }
    write("motion.bin", &bytes).unwrap();
    bytes.clear();
    let mut n = 0x5ca1ab1eu32;
    for i in 0..96 {
        n = n.wrapping_mul(1664525).wrapping_add(1013904223);
        let slot = i % 28;
        let birth = i * 19;
        let axis = i % 3;
        let dims = 2 + (i / 3) % 2;
        let shape = (i / 6) % 4;
        let t = fx_fraction(n);
        let initial = fx_initial(n, slot, birth, axis, dims, 2.1, 1., 4.);
        let offset = fx_offset(slot, 384, 13);
        let elapsed = if i % 4 == 0 { 0 } else { i * 21 };
        let clock = |q| {
            fx_slot(
                elapsed,
                1,
                17,
                0xfffffff0,
                0,
                127,
                i * 9,
                1,
                i % 3 == 0,
                offset,
                9216,
                i % 5 == 0,
                q,
            )
        };
        for x in [
            n,
            slot,
            birth,
            axis,
            dims,
            shape,
            fx_mix(n),
            fx_draw(n, slot, birth, 5),
            t.to_bits(),
            fx_life(36., 8., n).to_bits(),
            fx_origin(shape, axis, dims, 2., 3., 4., t, 0.5, 0.75).to_bits(),
            fx_direction(axis, dims, 2.1, t, 0.75).to_bits(),
            fx_frame(2, 8, t),
            initial.to_bits(),
            fx_place(
                n, slot, birth, axis, dims, shape, 2., 3., 4., 8., initial, -9.8, 0.3, t,
            )
            .to_bits(),
            fx_tint(n, 0x90807060),
            offset,
            elapsed,
            i * 9,
            (i % 3 == 0) as u32,
            (i % 5 == 0) as u32,
            clock(false),
            clock(true),
        ] {
            bytes.extend(x.to_le_bytes());
        }
    }
    write("draw.bin", &bytes).unwrap();
    for (name, text) in [
        ("definition", TEXT),
        ("full", exact_game_fx::WGSL),
        ("local", exact_game_fx::LOCAL_WGSL),
        ("vertex", exact_game_fx::REGION_VERTEX),
        ("picture", exact_game_fx::REGION_PICTURE),
    ] {
        write(format!("{name}.rust"), text).unwrap();
    }
    let mut cases = Vec::new();
    for src in [
        "",
        "fn fx_test(dimensions: f32) -> f32 { return dimensions - -1.0f; }",
        "dimensions start_phase quotient phase_borrow velocity fraction fraction1 _velocity",
        "  \t\r\n\x0c\x0b x_2 9a  ß界  + + - - / / < < > > & & | | = = ! ! ",
    ] {
        for short in [false, true] {
            let (out, n) = exact_game_fx::minify::compact::<256>(src, short);
            cases.extend([
                u8::try_from(src.len()).unwrap(),
                u8::try_from(n).unwrap(),
                short as u8,
            ]);
            cases.extend(src.as_bytes());
            cases.extend(out);
        }
    }
    write("compact.bin", cases).unwrap();
}
