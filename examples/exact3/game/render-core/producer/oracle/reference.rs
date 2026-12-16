#![allow(dead_code, unused_variables, unused_imports, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use exact_game_render_core::{Adding, Renderer};
use exact_gpu_device::Capabilities;
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for w in v {
        print!(" {}", w)
    }
    println!()
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    leases();
    batches();
    for i in 0..64u32 {
        let b = |n: u32| i & (1 << n) != 0;
        let mut p = Pipeline::new(if b(0) { Role::Color } else { Role::DepthOnly }, "v", &[]);
        p.cull_back = b(1);
        p.cull_front = b(2);
        p.depth_write = b(3);
        let samples = if b(5) {
            SampleCount::Four
        } else {
            SampleCount::One
        };
        row(
            "variant",
            vec![
                i,
                samples as u32,
                variant_index((samples, b(4))) as u32,
                p.cull_mode() as u32,
                p.writes_depth(b(4)) as u32,
            ],
        );
        let pass = ScheduledPass {
            role: if b(5) {
                p.role
            } else if b(0) {
                Role::DepthOnly
            } else {
                Role::Color
            },
            post: b(0).then_some(()),
            name: "test",
        };
        let mut reg = Registrar {
            registered: Registered {
                post: b(1).then_some(()),
                passes: if b(3) {
                    vec![]
                } else if b(4) {
                    vec!["test"]
                } else {
                    vec!["other"]
                },
                pipelines: vec![p],
                selection: None,
                record: b(2),
            },
        };
        row("draws", vec![i, reg.registered.draws(&pass, b(2)) as u32]);
        let vals = &[0, 9, 0xffffffff][..(i % 4) as usize];
        reg.shader_part(i, vals);
        let mut v = vec![i];
        let words = reg.registered.selection.unwrap_or_default();
        v.push(words.len() as u32);
        v.extend(words);
        row("part", v);
    }
    for bits in [0, 1, 512, u32::MAX] {
        let mut r = Renderer::new(Capabilities(bits), 1, 88);
        let a = Adding::new(&mut r);
        row("adding", vec![bits, a.capabilities().0]);
    }
    for tick in [0, 1, 17, 1 << 32, u64::MAX] {
        for phase in [
            0.0,
            0.0001,
            0.5,
            0.99999,
            1.0,
            -1.0,
            8388608.0,
            1.5e7,
            2e7,
            f32::NAN,
        ] {
            let mut v = vec![tick as u32, (tick >> 32) as u32, phase.to_bits()];
            v.extend(
                tail(exact_game_core::Tick(tick), phase)
                    .chunks_exact(4)
                    .map(|a| u32::from_le_bytes(a.try_into().unwrap())),
            );
            row("time", v);
        }
    }
    for src in ["", "x", ">,\n}", "abc>,\n}xyz>,\n}", ">,\n", "\0>,\n}α"] {
        let mut dst = src.to_string();
        splice_time(&mut dst);
        let mut v = vec![src.len() as u32, dst.len() as u32];
        v.extend(src.bytes().chain(dst.bytes()).map(u32::from));
        row("splice", v);
    }
    for (w, h) in [(0, 4), (4, 0), (1, 1), (5, 7), (5, 8), (8, 5), (4, 4), (8, 16), (128, 32)] {
        for fmt in [
            Format::Rgba8Unorm,
            Format::Rgba8UnormSrgb,
            Format::R8Unorm,
            Format::Astc4x4Unorm,
            Format::Astc8x8Unorm,
        ] {
            let a = Array {
                binding: 0,
                name: "a",
                size: [w, h],
                layers: 2,
                format: fmt,
                levels: 5,
                length: |_| 0,
            };
            for level in [0, 1, 2, 3, 4, 5, 9, 32] {
                let ([x, y], o) = a.mip(level);
                row("mip", vec![w, h, level, fmt as u32, x, y, o as u32]);
                for layers in [0, 1] {
                    row(
                        "array",
                        vec![
                            w,
                            h,
                            layers,
                            fmt as u32,
                            level,
                            array_ok::<false>([w, h], layers, fmt, level) as u32,
                            array_ok::<true>([w, h], layers, fmt, level) as u32,
                        ],
                    );
                }
            }
        }
    }
    for (w, h, s) in [
        (0, 1, vec![4]),
        (1, 0, vec![4]),
        (1, 1, vec![]),
        (1, 1, vec![4, 4]),
        (8, 2, vec![64]),
        (8, 2, vec![64, 16, 8, 4]),
        (8, 2, vec![64, 15]),
        (1, 4, vec![16, 8, 4]),
        (u32::MAX, 2, vec![4]),
        (1 << 29, 2, vec![4]),
    ] {
        let levels = s.iter().map(|&n| vec![0; n as usize]).collect();
        let n = std::panic::catch_unwind(|| mip_ok([w, h], levels)).unwrap_or(0);
        let mut v = vec![w, h, n as u32, s.len() as u32];
        v.extend(s);
        row("texture", v);
    }
    for i in 0..64u32 {
        let b = |n: u32| i & (1 << n) != 0;
        let (held, placed) = route(b(0).then_some(&(i % 5)), (i % 7) as usize);
        row(
            "rows",
            vec![
                i,
                held as u32,
                placed as u32,
                source(b(0), b(1), b(2), b(3), b(4), b(5)),
            ],
        );
        for clip in [0, 1, 2] {
            let draw = Draw {
                clip_id: b(1).then_some(Id { slot: 1 }),
                clip,
                sort: if b(2) { u64::MAX } else { u64::MAX - 1 },
                ordered_by_pose: b(3),
            };
            row("check", vec![i, clip, refusal(b(0), draw, b(4))]);
        }
    }
}

// Exercise the public Adding loan repeatedly with the depth-only setup from
// displayed_tick. A renderer exposes exactly one shader per published slot.
struct Depth;
impl exact_game_render_core::Producer for Depth {
    fn register(&mut self, r: &mut exact_game_render_core::Registrar<'_>) {
        r.name("depth");
        r.pipeline(exact_game_render_core::Pipeline::new(Role::DepthOnly, "vertex", &[]));
    }
    fn sync(&mut self, _: &exact_game_render_core::Changes<'_>, _: &mut exact_game_render_core::Records<'_>) {}
    fn draw(&self, _: Role, _: &mut exact_game_render_core::Pass<'_>) {}
    fn report(&self, _: &exact_game_render_core::ViewMath, _: &mut exact_game_render_core::Reported<'_>) {}
}
fn leases() {
    for n in [0, 1, 2, 64] {
        let mut renderer = Renderer::new(Capabilities(7), 1, 88);
        let mut a = Adding::new(&mut renderer);
        for _ in 0..n { a.add(Depth); }
        row("leases", vec![n, a.capabilities().0, renderer.shaders().len() as u32]);
    }
}

fn batches() {
    let mut seed = 0x1c983baf_u32;
    for n in 0..=32 {
        let mut rows = Buckets { by: vec![], placed: vec![] };
        let mut words = vec![n];
        for j in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let route = (seed >> 24) % 9;
            words.push(route);
            push(&mut rows, (route < 8).then_some(&route), j);
        }
        words.push(rows.by.len() as u32);
        for group in rows.by {
            words.push(group.len() as u32);
            words.extend(group);
        }
        words.push(rows.placed.len() as u32);
        words.extend(rows.placed);
        row("buckets",words);
    }
}
