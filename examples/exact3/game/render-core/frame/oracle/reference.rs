#![allow(dead_code, unused_variables, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for word in v {
        print!(" {}", word)
    }
    println!()
}
fn main() {
    use exact_game_render_core::Placed;
    let mut seed = 0xba51_5eedu32;
    for layer in [i32::MIN, -1, 0, 1, i32::MAX] {
        for first in [0, 0x80000000, 0x7f800001, 0x7fc0abcd, u32::MAX] {
            let mut next = || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                seed
            };
            let rect = [first, next(), next(), next()];
            let depth = next();
            let tint = next();
            let p = Placed::new(rect.map(f32::from_bits), f32::from_bits(depth));
            let mut data = rect.to_vec();
            data.extend([depth, layer as u32, tint]);
            for value in [p, p.layer(layer), p.tint(tint.to_le_bytes()).layer(layer)] {
                data.extend(value.rect.map(f32::to_bits));
                data.extend([value.depth.to_bits(), value.layer as u32, u32::from_le_bytes(value.tint)]);
            }
            row("placed", data);
        }
    }
    for n in 0..243u32 {
        let flags: [u32; 5] = std::array::from_fn(|i| (n / 3u32.pow(i as u32)) % 3);
        for j in 0..4 {
            let source = if j & 1 != 0 {
                PassTarget::Depth(1, [2, 2])
            } else {
                PassTarget::View
            };
            let passes = flags.map(|f| pass(f, source));
            let mut data = vec![j];
            data.extend(flags);
            for i in 0..5 {
                data.push(
                    depth_ops(&passes, i, source, |_, p| p.target, j & 2 != 0).map_or(
                        0,
                        |(load, keep)| {
                            1 + 2 * matches!(load, DepthLoad::Load) as u32
                                + 4 * (keep == Keep::Store) as u32
                        },
                    ),
                );
            }
            row("depth", data)
        }
    }
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for n in 0..81u32 {
        let flags: [u32; 4] = std::array::from_fn(|i| (n / 3u32.pow(i as u32)) % 3);
        for i in 0..8u32 {
            let mut p = flags
                .map(|flag| {
                    let mut p = pass(flag, PassTarget::View);
                    if flag == 2 {
                        p.depth_from = Some(PassTarget::View)
                    }
                    p
                })
                .to_vec();
            let mut tail = pass(
                1,
                PassTarget::Linear(1, [2, if i & 4 != 0 { 2 } else { 4 }]),
            );
            tail.depth_from = Some(PassTarget::View);
            tail.color_only = i & 1 != 0;
            tail.clear_depth = i & 2 != 0;
            p.push(tail);
            let valid = std::panic::catch_unwind(|| check_depth(&p, [2, 2])).is_ok();
            let mut data = vec![i, valid as u32];
            data.extend(flags);
            row("share", data)
        }
    }
    colour::exercise();
    walks();
    admission::exercise();
    uniforms();
    std::panic::set_hook(hook);
    for i in 0..1024u32 {
        let bit = |n: u32| i & (1 << n) != 0;
        let mut p = pass(
            1,
            if bit(6) {
                PassTarget::Linear(0, [4, 4])
            } else {
                PassTarget::View
            },
        );
        p.post = bit(2).then_some(());
        p.encoded_only = bit(3);
        let load = if bit(8) {
            DepthLoad::Clear(Scalar::new(0.))
        } else {
            DepthLoad::Load
        };
        let keep = if bit(9) { Keep::Discard } else { Keep::Store };
        let judge = Judge {
            gpu: Gpu {
                has_lit_post: bit(5),
            },
        };
        let msaa = judge.samples(
            if bit(0) {
                SampleCount::Four
            } else {
                SampleCount::One
            },
            bit(1),
            &p,
            bit(4).then_some(()),
            bit(7).then_some((load, keep)),
        );
        let phase = if bit(4) { 1. } else { 0.5f32 };
        let emit = CheckedBatch {
            range: (0, i & 7),
            spans: if bit(3) { vec![0] } else { vec![] },
        }
        .emits();
        row(
            "sample",
            vec![
                i,
                msaa as u32,
                phase.to_bits(),
                settled(bit(0), phase, bit(1) || bit(2) || bit(3)) as u32,
                emit as u32,
            ],
        )
    }
    for i in 0..64u32 {
        let rect = [-0., -5., 100.25, i as f32 - 32.0];
        let grid = [i + 1, 128, 8, 9, i + 1, 27];
        let v = LookReport {
            pixel_grid: (i != 0)
                .then_some(([grid[0], grid[1]], [grid[2], grid[3], grid[4], grid[5]])),
        };
        let mut data = vec![i];
        data.extend(grid);
        data.extend(rect.map(f32::to_bits));
        data.extend(v.virtual_rect(rect).map(f32::to_bits));
        let tick = report_tick(i as u64);
        data.push(tick as u32);
        let d = Draw::new((i as u64) << 33).words([i, u32::MAX - i]);
        data.extend([d.sort as u32, (d.sort >> 32) as u32]);
        data.extend(d.words);
        let mut writer = Writer { bytes: vec![7; 3] };
        let bytes: Vec<_> = (0..i).map(|x| (x * 137) as u8).collect();
        let range = writer.arena(&bytes);
        data.extend([range.offset, range.length]);
        data.extend(writer.bytes.into_iter().map(u32::from));
        row("report", data)
    }
}

fn uniforms() {
    // All four read slots, the development fault and dimensions that
    // round on conversion to f32. NaN payloads remain raw in both matrices.
    for i in 0..20u32 {
        let n = (i % 5) as usize;
        let size = [u32::MAX - i, (1 << 24) + i];
        let phase = if i < 10 { 0.5f32 } else { -0.0 };
        let base = i | 0xfe001200;
        let matrix = std::array::from_fn(|j| f32::from_bits(0x7f800001 + j as u32));
        let mats: [[f32;16];4] = std::array::from_fn(|m| std::array::from_fn(|j|
            f32::from_bits((16*m+j+1) as u32 * 0x01234567)));
        let bytes = pack(matrix, size, phase, base, i % 2 == 0, &mats[..n]);
        let mut v = vec![n as u32, i % 2, size[0], size[1], phase.to_bits(), base];
        v.extend(matrix.map(f32::to_bits));
        for matrix in mats { v.extend(matrix.map(f32::to_bits)); }
        v.extend(bytes.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())));
        row("uniforms", v);
    }
}
