#![allow(unused_variables, unused_imports, dead_code)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for n in v {
        print!(" {}", n)
    }
    println!()
}
mod target_reference;
mod lazy_reference;
mod allocation_reference;
use allocation_reference::producer;
fn main() {
    for i in 0..128 {row("allocation",allocation_reference::trace(i));}
    for i in 0..128 {row("lazy_trace",lazy_reference::trace(i));}
    for i in 0..128 {row("targets",target_reference::trace(i));}
    for i in 0..128 {row("retire",retire_trace::trace(i));}
    for i in 0..40 {row("cache",cache_trace::trace(i));}
    for i in 0..256 {
        row("emission", if i%2==0 { emission_trace::trace::<false>(i) }
                        else { emission_trace::trace::<true>(i) });
    }
    for n in [1,2,63,64,65,127] {
        for now in 0..2 { row("zero_trace", zero_trace::trace(n,now)); }
    }
    for i in 0..128u32 {
        let b = |n: u32| i & (1 << n) != 0;
        let mut users = Row {
            users: [(i % 3) as usize, ((i / 3) % 3) as usize],
        };
        let index = usize::from(b(4));
        users.users[index] += 1;
        let (unused, depth) = release(&mut users, b(4).then_some(1), b(5));
        row(
            "users",
            vec![
                i,
                unused as u32,
                depth as u32,
                users.users[0] as u32,
                users.users[1] as u32,
            ],
        );
        let mut e = Emit {
            bound_zero: b(0),
            producer: 0,
            now: 0,
            zero_base: Zero(b(1)),
            w: Writer::default(),
        };
        let start = if b(2) { 4 } else { 0 };
        let first = if b(3) { 5 } else { 22 };
        let base = if b(4) { -5 } else { 8 };
        e.draw_span([3, 4], b(5), (first, 7, base), (start, start + 3));
        let mut v = vec![i, first, base as u32, start, e.bound_zero as u32, 0];
        for cmd in e.w.commands {
            match cmd {
                Command::SetBindGroup(_, n) => v[5] = if n == 7 { 1 } else { 2 },
                Command::Draw(d, s) | Command::DrawIndexed(d, _, s) => {
                    v.extend([d.start, d.end, s.start, s.end])
                }
            }
        }
        row("draw", v);
        let pipeline = Pipeline {
            role: if b(0) { Role::DepthOnly } else { Role::Color },
            linear: b(4),
        };
        let reg = Registered {
            name: if b(1) { "post" } else { "lit" },
        };
        let sample = if b(2) {
            Gpu::<true> { has_lit_post: b(3) }.pipeline_samples(&reg, &pipeline)
        } else {
            Gpu::<false> { has_lit_post: b(3) }.pipeline_samples(&reg, &pipeline)
        };
        row("single", vec![i, (sample == SampleCount::One) as u32]);
        let f = if b(0) {
            Format::Rgba8Unorm
        } else {
            Format::Depth32Float
        };
        let old = b(2).then_some(Named {
            size: [1 + b(4) as u32, 1 + b(5) as u32],
            format: if b(6) { Format::R8Unorm } else { f },
            attachment: b(3).then_some(()),
        });
        row("named", vec![i, plan(old, [1, 1], f, b(1))]);
        let format = if b(1) {
            Format::Depth32Float
        } else {
            Format::Rgba8Unorm
        };
        row(
            "held",
            vec![
                i,
                targeted(
                    b(0).then_some(([1, 2], format)),
                    [1, 2],
                    format,
                    if b(2) { format } else { Format::R8Unorm },
                    b(3),
                    b(4),
                ) as u32,
            ],
        );
    }
    for n in [0, 1, 4, 255, 256, 257, 511, 512, 513, 16384, 16385, 1 << 30] {
        let (o, c) = scratch(n);
        row("room", vec![n as u32, o as u32, c as u32]);
    }
    for i in 0..64u32 {
        let mut planned = vec![];
        let mut v = vec![];
        for j in 0..6 {
            let p = (i >> j) & 1;
            let start = (i + j) % 3;
            let end = start + ((i >> j) % 3);
            planned.push(Plan {
                producer: p as usize,
                batches: vec![Batch {
                    spans: vec![(start, end)],
                }],
            });
            v.extend([p, start, end]);
        }
        let ds = distinct(&[planned]);
        v.push(ds.len() as u32);
        for (p, a, b) in ds {
            v.extend([p as u32, a, b])
        }
        row("zero", v)
    }
    for (kind, stage) in [
        (1, Stages::Vertex),
        (2, Stages::Fragment),
        (3, Stages::VertexFragment),
    ] {
        for n in 0..=8 {
            let d = || Declaration {
                rows: (1..=n).map(|i| (i, 16, stage)).collect(),
            };
            for binding in [0, 1, n, n + 1] {
                for bytes in [0, 3, 4, 16] {
                    row(
                        "declare",
                        vec![
                            kind,
                            n,
                            binding,
                            bytes,
                            d().declare(binding, bytes as u64, stage) as u32,
                        ],
                    );
                }
            }
        }
    }
    let d = Declaration {
        rows: vec![(2, 16, Stages::Vertex), (5, 32, Stages::Fragment)],
    };
    for binding in [0, 2, 5, 7] {
        for offset in [0, 1, 12, 16, 28, 32, u64::MAX - 3] {
            for len in [0, 1, 4, 8, 16, 32] {
                row(
                    "write",
                    vec![
                        binding,
                        offset as u32,
                        (offset >> 32) as u32,
                        len,
                        d.find(binding, offset, &vec![0; len as usize]) as u32,
                    ],
                );
            }
        }
    }
    for a in [0, 1, 0xffffffff, u64::MAX - 3] {
        for b in [0, 1, 4, 0xffffffff] {
            row(
                "fits",
                vec![
                    a as u32,
                    (a >> 32) as u32,
                    b,
                    Image::fits(a as usize, b as usize) as u32,
                ],
            );
        }
    }
    for i in 0..=3u32 {
        for j in 0..=7u32 {
            let rows: Vec<_> = (0..i + j)
                .map(|k| {
                    (
                        k + 1,
                        16,
                        if k < i {
                            Stages::Vertex
                        } else {
                            Stages::Fragment
                        },
                    )
                })
                .collect();
            for (kind, stage) in [
                (1, Stages::Vertex),
                (2, Stages::Fragment),
                (3, Stages::VertexFragment),
            ] {
                let mut d = Declaration { rows: rows.clone() };
                row("mixed", vec![i, j, kind, d.declare(11, 4, stage) as u32]);
            }
        }
    }
}
