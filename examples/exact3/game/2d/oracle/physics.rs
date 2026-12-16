struct Capacity(usize);
impl Capacity {
    fn capacity(&self) -> usize {
        self.0
    }
}

fn physics(seed: &mut u32) {
    use exact_game_fx::{Emit, Id, Tick};
    let d = ParticleOptions::default();
    row("defaults", &[d.hz, d.slots, d.ring_entries]);
    for n in budget_cases().into_iter().chain([0, u32::MAX]) {
        for rings in [0, 1, 4, 5, 6] {
            let mut c = [n, rings, 1];
            for (slots, entries) in [(128, 0), (128, 5), (0, 0), (1, 1)] {
                let next = spend(c[0], c[1], c[2] != 0, slots, entries);
                row(
                    "credit",
                    &[c[0], c[1], c[2], slots, entries, next[0], next[1], next[2]],
                );
                c = next;
            }
        }
    }
    for cap in [None, Some(0), Some(1), Some(31)] {
        for b in [false, true] {
            row(
                "entries",
                &[
                    cap.is_some() as u32,
                    cap.unwrap_or(0) as u32,
                    b as u32,
                    entries(b, cap.map(Capacity)),
                ],
            );
        }
    }
    for start in [None, Some(0), Some(u32::MAX)] {
        let mut a = Emit::burst(Id(0)).now;
        a.seed = start;
        for case in 0..9 {
            let mut b = a;
            match case {
                0 => b.phase = 2,
                1 => b.since = Tick(1),
                2 => b.since = Tick(1 << 32),
                3 => b.effect = Id(42),
                4 => b.burst = !a.burst,
                5 => b.seed = Some(0),
                6 => b.seed = None,
                7 => b.seed = Some(7),
                _ => b.extent += 1.,
            }
            let mut words = Vec::new();
            for g in [a, b] {
                words.extend([
                    g.effect.0,
                    g.since.0 as u32,
                    (g.since.0 >> 32) as u32,
                    g.phase as u32,
                    g.burst as u32,
                    g.seed.is_some() as u32,
                    g.seed.unwrap_or(0),
                ]);
            }
            words.push(generation(a, &b) as u32);
            row("generation", &words);
        }
    }
    for tick in [0, 1, 1 << 32, u64::MAX] {
        for phase in [
            f32::NEG_INFINITY, f32::from_bits(1), f32::from_bits(0x80000001),
            0.,
            -0.,
            0.5,
            0.999999,
            f32::from_bits(0x3f7fffff),
            1.,
            f32::from_bits(0x3f800001),
            f32::from_bits(0x7f800001),
            1.25,
            -1.,
            f32::INFINITY,
            f32::NAN,
        ] {
            let t = clock(Tick(tick), phase);
            row(
                "clock",
                &[
                    tick as u32,
                    (tick >> 32) as u32,
                    phase.to_bits(),
                    t.tick.0 as u32,
                    (t.tick.0 >> 32) as u32,
                    t.phase as u32,
                ],
            );
        }
    }
    for (l, f) in factors().into_iter().chain([
        (1, f32::NAN),
        (3, f32::INFINITY),
        (-7, -1.),
        (i16::MIN, 3.),
        (2, -0.),
    ]) {
        let p = PixelArt::new([1, 1]).parallax(1, 0.).parallax(-7, 0.5);
        let state = pixel::PixelState::new(p.clone());
        let status = std::panic::catch_unwind(|| p.parallax(l, f)).is_err();
        row(
            "pixel",
            &[
                l as u16 as u32,
                f.to_bits(),
                status as u32,
                state.parallax(l, 0).to_bits(),
            ],
        );
    }
    for i in 0..32 {
        let bytes: [u8; 48] = std::array::from_fn(|_| random(seed) as u8);
        let p = late::PicturePayload {
            bytes,
            region: Region::Cell(0),
            flip: [false; 2],
        };
        let a: [u32; 7] = std::array::from_fn(|_| random(seed));
        let m = a.map(f32::from_bits);
        let answer = arrival(
            p,
            Vec2::new(m[0], m[1]),
            [m[2], m[3], m[4], m[5]],
            a[6].to_le_bytes(),
        );
        let mut words = a.to_vec();
        for data in [bytes, answer] {
            for b in data.chunks_exact(4) {
                words.push(u32::from_le_bytes(b.try_into().unwrap()))
            }
        }
        row("arrived", &words);
        let flags = random(seed);
        let mut rgba = [255u8; 12];
        rgba[i % 12] = 0;
        for enabled in [false, true] {
            row(
                "lib",
                &[
                    enabled as u32,
                    flags,
                    i as u32,
                    fault(enabled, flags, i as u32) as u32,
                    cutout(enabled, &rgba) as u32,
                    i as u32 % 12,
                ],
            );
        }
    }
}

struct CameraProbe {
    camera: math::Vec3,
    snap: bool,
}
impl CameraProbe {
    fn camera_translation(&self) -> math::Vec3 {
        self.camera
    }
    fn snapping(&self) -> bool {
        self.snap
    }
}
fn view_cases() {
    for bits in [
        [0, 0x80000000, 0x3f800000],
        [0x42708023, 0xc1100000, 0x83a25fa1],
        [0x7fcabcde, 1, 0x7f800000],
    ] {
        let [x, y, z] = bits.map(f32::from_bits);
        for snap in [false, true] {
            for seed in [false, true] {
                let view = CameraProbe {
                    camera: math::Vec3::new(x, y, z),
                    snap,
                };
                let mut bytes = [33; 16];
                if seed {
                    CameraProbe::write_view_z(&view, &mut bytes)
                } else {
                    CameraProbe::write_view(&view, &mut bytes)
                }
                let mut words = bits.to_vec();
                words.extend([snap as u32, seed as u32]);
                words.extend(
                    bytes
                        .chunks_exact(4)
                        .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
                );
                row("view", &words);
            }
        }
    }
}
