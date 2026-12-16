#![allow(unused_variables, dead_code, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for n in v {
        print!(" {}", n)
    }
    println!()
}
fn main() {
    let mut seed = 0x57ab1eu32;
    for n in [0, 1, 2, 3, 4, 5, 9, 13, 16, 17, 31, 32, 33, 63, 64] {
        for style in 0..5 {
            let mut data = vec![n];
            let mut rows: Vec<_> = (0..n)
                .map(|i| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let key = match style {
                        0 => i,
                        1 => u32::MAX - i,
                        2 => seed % 4,
                        3 => 0x80000000,
                        _ => seed,
                    };
                    data.push(key);
                    (key, i)
                })
                .collect();
            exact_game_core::data::shared_sort_by_key(&mut rows, |d| d.0 as u64);
            data.extend(rows.iter().map(|row| row.1));
            row("blend_order", data);
        }
    }
    for count in 1..=4 {
        for ordinary in 0..=count {
            for fit in [false, true] {
                for clear in [false, true] {
                    for n in [0, 1, 3, 6, 64] {
                        if ordinary == count && n != 0 {
                            continue;
                        }
                        let tiles: Vec<_> = (0..n)
                            .map(|i| (count - 1 - i % (count - ordinary)) as u32)
                            .collect();
                        let mut v = vec![
                            count as u32,
                            ordinary as u32,
                            if fit { ordinary as u32 } else { 0 },
                            clear as u32,
                            n as u32,
                        ];
                        v.extend(&tiles);
                        if let Some(mut passes) = plans::merge(count, ordinary, fit, &tiles, clear)
                        {
                            let scene = passes.pop().unwrap();
                            v.push(
                                passes.len() as u32 + ((count - scene.reads.len()) as u32) * 256,
                            );
                            for pass in passes {
                                let target = ["a", "b", "c", "d"]
                                    .iter()
                                    .position(|&s| s == pass.name)
                                    .unwrap();
                                let code = if pass.clear_only {
                                    65
                                } else {
                                    pass.tile.map_or(0, |t| t[0] + 1)
                                };
                                v.push(target as u32 + 4 * u32::from(pass.clear_depth) + 8 * code);
                            }
                        } else {
                            v.push(0)
                        }
                        row("plans", v);
                    }
                }
            }
        }
    }
    std::panic::set_hook(Box::new(|_| {}));
    for i in 0..48u32 {
        let mut r = pixel_trials::Runtime {
            allow_integer_scale: true,
            allow_snapping: true,
            ..Default::default()
        };
        let ids = [u32::MAX, 7, 15, 23];
        let mut v = vec![];
        for j in 0..14 {
            let id = ids[([0, 1, 2, 3, 1, 0, 1, 1, 2, 2, 3, 0, 0, 1][j] + (i as usize % 4)) % 4];
            let width = if j == 7 {
                0
            } else if j == 8 {
                9
            } else {
                4
            };
            let height = if j == 9 {
                9
            } else if j == 10 {
                0
            } else {
                4
            };
            let remove = matches!(j, 5 | 11);
            let rgba = if j == 4 {
                i
            } else {
                i.wrapping_mul(0x91234567)
            };
            let snap = (i & 1 != 0) ^ (j == 6);
            let integer = i & 2 == 0;
            let old = r.views.contains_key(&id);
            let code = if remove {
                if r.views.remove(&id).is_some() {
                    3
                } else {
                    0
                }
            } else {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    r.attach(
                        ViewId(id),
                        ([width, height], integer, rgba.to_le_bytes(), snap),
                        Some([8, 8]),
                    )
                }));
                match result {
                    Ok(false) => 0,
                    Ok(true) if old => 1,
                    Ok(true) => 2,
                    Err(e) if e.downcast_ref::<&str>() == Some(&"virtual") => 6,
                    Err(_) => 272,
                }
            };
            v.extend([
                id,
                width,
                height,
                integer as u32,
                rgba,
                snap as u32,
                remove as u32,
                code,
                r.views.len() as u32,
            ]);
            match r.views.get(&id) {
                Some(p) => v.extend([
                    p.virtual_size[0],
                    p.virtual_size[1],
                    p.integer_scale as u32,
                    u32::from_le_bytes(p.bars),
                    p.snapping as u32,
                ]),
                None => v.extend([0; 5]),
            }
        }
        row("grids", v);
    }
    let _ = std::panic::take_hook();
    for i in 0..256u32 {
        let rgba = i.wrapping_mul(0x51234567);
        let mut v = vec![i, rgba];
        v.extend(rgba.to_le_bytes().map(|x| (f32::from(x) / 255.0).to_bits()));
        row("bars", v);
    }
    for old in 0..8 {
        for fresh in 0..8 {
            for flags in 0..8 {
                let targets = |i: u32| {
                    use exact_game_render_core::PassTarget::*;
                    let mut rows = vec![];
                    if i != 0 {
                        rows.push(retire::Row {
                            target: match i {
                                1 => View,
                                2 => Depth("a", [2, 3]),
                                3 => Color("a", [2, 3]),
                                4 => Linear("a", [2, 3]),
                                5 => Linear("b", [2, 3]),
                                6 => Linear("a", [3, 3]),
                                _ => Linear("a", [2, 4]),
                            },
                            color_only: flags & 4 != 0,
                        });
                        if i >= 4 {
                            rows.insert(
                                0,
                                retire::Row {
                                    target: View,
                                    color_only: false,
                                },
                            );
                        }
                    }
                    rows
                };
                let seat = retire::Seat {
                    schedule: targets(old),
                };
                let next = targets(fresh);
                let mut v = vec![flags, old, fresh];
                for r in seat.schedule.iter().chain(&next) {
                    use exact_game_render_core::PassTarget::*;
                    let cols = match r.target {
                        View => [0; 4],
                        Depth(_, s) => [1, 1, s[0], s[1]],
                        Color(_, s) => [2, 1, s[0], s[1]],
                        Linear(name, s) => [3, if name == "a" { 1 } else { 2 }, s[0], s[1]],
                        _ => unreachable!(),
                    };
                    v.extend(cols);
                    v.push(r.color_only as u32);
                }
                let answer = if flags & 2 != 0 {
                    retire::check::<true>(seat, next)
                } else {
                    retire::check::<false>(seat, next)
                };
                v.push(answer as u32);
                row("retire", v);
            }
        }
    }
    for mask in 0..16 {
        let mut b = Batch::new(PipelineId(47), GeometryId(12, 13, 14));
        if mask & 1 != 0 {
            b = b
                .counted(PipelineId(99), 11)
                .counted(PipelineId(0), u32::MAX);
        }
        if mask & 2 != 0 {
            b = b.range(1, 2).range(0, 99);
        }
        if mask & 4 != 0 {
            b = b.base_vertex(i32::MIN);
        }
        if mask & 8 != 0 {
            b = b.keys((u64::MAX - 2)..42);
        }
        let mut v = vec![
            mask,
            b.pipeline.0,
            b.geometry.0,
            b.counted.is_some() as u32,
            b.counted.map_or(0, |p| p.0 .0),
            b.counted.map_or(0, |p| p.1),
            b.range.is_some() as u32,
            b.range.unwrap_or_default().0,
            b.range.unwrap_or_default().1,
            b.base_vertex as u32,
            b.keys.start as u32,
            (b.keys.start >> 32) as u32,
            b.keys.end as u32,
            (b.keys.end >> 32) as u32,
        ];
        for i in 0..14 {
            let mut c = b.clone();
            match i {
                0 => c.pipeline.0 += 1,
                1 => c.geometry.0 += 1,
                2 => c.geometry.1 += 1,
                3 => c.geometry.2 += 1,
                4 => c.counted = None,
                5 => c.range = None,
                6 => c.base_vertex += 1,
                7 => c.keys.start ^= 1,
                8 => c.keys.end ^= 1,
                9 => c.draw_counted = None,
                10 => c = c.counted(PipelineId(3), u32::MAX),
                11 => c = c.counted(PipelineId(0), 0),
                12 => c = c.range(1, 99),
                _ => c = c.range(0, 1),
            }
            v.push((c == b) as u32);
        }
        row("batch", v);
    }
    for i in 0..64u32 {
        let bit = |n: u32| i & (1 << n) != 0;
        let b = CheckedBatch {
            deferred: bit(0),
            spans: vec![(0, 4), (i, i + 5), (9, 9)],
        };
        row("draws", vec![i, b.draws(bit(1)) as u32]);
        let pipe = || Pipe {
            role: if bit(3) { Role::DepthOnly } else { Role::Color },
            linear: bit(4),
        };
        let r = producer::Registered {
            variants: if bit(0) { vec![(0, 1)] } else { vec![] },
            pipelines: if bit(5) {
                vec![pipe()]
            } else {
                vec![pipe(), pipe()]
            },
        };
        let p = ScheduledPass {
            target: if bit(1) {
                PassTarget::Linear(0)
            } else {
                PassTarget::View
            },
            encoded_only: bit(2),
        };
        row(
            "post",
            vec![i, matches_target(&r, 0, &p).unwrap_or(u32::MAX)],
        );
    }
    for i in 0..8u32 {
        for id in [0, 1, 31, 32, 63, 64, 65, 12345, u32::MAX] {
            let mut r = Renderer::default();
            let v = ViewId(id);
            r.lit.state(v, i & 1 != 0, [i & 2 != 0, i & 4 != 0]);
            let asked = r.lit.asked(v);
            r.lit.state(ViewId(64), false, [false, false]);
            r.unlight(v);
            let error = r.unlit().unwrap_err();
            let mut data = vec![
                i,
                id,
                asked as u32,
                r.lit.asked(v) as u32,
                error.data.code[1..].parse().unwrap(),
            ];
            match error.data.arguments[0] {
                exact_game_core::data::refusal::Argument::Unsigned(x) => data.push(x as u32),
                _ => panic!(),
            }
            data.extend(error.to_string().bytes().map(u32::from));
            assert!(r.unlit().is_ok());
            row("lit", data)
        }
    }
    for (x, y) in [(1, 1), (4, 3), (8, 8), (16, 9), (u32::MAX, 1)] {
        for (w, h) in [
            (0, 0),
            (4, 2),
            (3, 3),
            (4, 3),
            (8, 6),
            (9, 8),
            (32, 47),
            (99, 54),
            (u32::MAX, u32::MAX),
        ] {
            for integer_scale in [false, true] {
                let p = PixelView {
                    virtual_size: [x, y],
                    integer_scale,
                };
                let mut v = vec![
                    x,
                    y,
                    w,
                    h,
                    integer_scale as u32,
                    p.check_extent([w, h]).is_ok() as u32,
                ];
                if v[5] != 0 {
                    v.extend(p.viewport([w, h]))
                }
                row("grid", v);
            }
        }
    }
    for (first, count, n) in [
        (0, 0, 0),
        (0, 1, 1),
        (1, 5, 6),
        (2, 5, 6),
        (7, 1, 6),
        (u32::MAX, 1, u32::MAX),
        (u32::MAX, 0, u32::MAX),
    ] {
        for (a, b) in [
            (0, 0),
            (0, 4),
            (1, 4),
            (3, 5),
            (0x80000000, 0x80000004),
            (u32::MAX, u32::MAX),
        ] {
            for base in [i32::MIN, -3, -1, 0, 1, 4, i32::MAX] {
                let (inside, ok) = fits(first, count, n, a, b, base as i64, 5);
                row(
                    "range",
                    vec![first, count, n, a, b, base as u32, inside as u32, ok as u32],
                );
            }
        }
    }
    for i in 0..128u32 {
        let z = [0.0, -0.0, -3.5, 2.0, 0.00005, 10000.0, 1.0, -1.0][(i % 8) as usize];
        let a = Vec3::new(0.0, 0.0, z);
        let b = if i & 8 == 0 {
            a
        } else {
            Vec3::new(-1.0, 2.0, -z)
        };
        let mut matrix = [0.0f32; 16];
        matrix[2] = -0.0;
        matrix[6] = -0.0;
        matrix[10] = 1.0;
        matrix[14] = -0.0;
        matrix[15] = if i & 16 != 0 { -1.0 } else { 1.0 };
        if i & 32 != 0 {
            matrix[2] = 1.5;
            matrix[6] = -0.25;
            matrix[11] = 0.5;
        }
        let phase = if i & 64 == 0 { 1.0 } else { 0.375 };
        let pose = |translation| Pose {
            translation,
            ..Pose::IDENTITY
        };
        let (key, moving) = depth_key(&matrix, pose(a), pose(b), phase);
        let mut v = vec![phase.to_bits(), key, moving as u32];
        v.extend(matrix.map(f32::to_bits));
        v.extend([a.x, a.y, a.z, b.x, b.y, b.z].map(f32::to_bits));
        row("depth", v)
    }
}
