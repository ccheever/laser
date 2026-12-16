#![allow(dead_code, unused_imports, unused_variables)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
include!(concat!(env!("OUT_DIR"), "/traces.rs"));
use exact_gpu_device::{AddressMode, Compare, Filter};
use std::panic::{catch_unwind, AssertUnwindSafe};
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for w in v {
        print!(" {}", w)
    }
    println!()
}
fn sampler(kind: u32, b: u32, f: Filter, a: AddressMode, m: Filter, n: u8) {
    let mut reg = producer::Reg::default();
    let mut r = producer::Registrar {
        registered: &mut reg,
    };
    let answer = catch_unwind(AssertUnwindSafe(|| match kind {
        0 => r.sampler(b, f),
        1 => r.sampler_address(b, f, a, m),
        2 => r.sampler_anisotropic(b, f, a, m, n),
        _ => r.comparison_sampler(b, f),
    }));
    let (code, binding) = match answer {
        Ok(()) => {
            let (slot, s, clamp) = reg.samplers.pop().unwrap();
            assert_eq!(s.mag, s.min);
            let compare = match s.compare {
                None => 0,
                Some(Compare::GreaterEqual) => 1,
                _ => panic!(),
            };
            (
                (s.address as u32) << 8
                    | (s.mag as u32) << 10
                    | (s.mipmap as u32) << 11
                    | compare << 12
                    | (clamp as u32) << 16,
                slot,
            )
        }
        Err(e) => {
            let text = e
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap();
            if text.starts_with("sampler anisotropy must be") {
                (4, 0)
            } else {
                assert!(text.starts_with("anisotropic sampler"));
                (5, 0)
            }
        }
    };
    assert!(reg.samplers.is_empty());
    row(
        "sampler",
        vec![
            kind, b, f as u32, a as u32, m as u32, n as u32, code, binding,
        ],
    )
}
fn shape(first: u32, values: &[u32], indices: Vec<u32>, count: u32) {
    let mut g = Geometry::new(
        "geom",
        &[VertexFormat::Float32],
        vec![0; count as usize * 4],
        Some(indices.clone()),
    );
    let mut v = vec![count, indices.len() as u32, first, values.len() as u32];
    v.extend(indices);
    v.extend(values);
    let m = g.indices.as_ref().unwrap();
    v.extend([m.stride() as u32, m.byte_len() as u32]);
    let written = catch_unwind(AssertUnwindSafe(|| g.write_indices(first, values)));
    match written {
        Ok(n) => v.extend([1, n as u32]),
        Err(_) => v.extend([0, 0]),
    }
    let m = g.indices.as_ref().unwrap();
    let (lo, hi) = g.reach(0, g.elements);
    v.extend([m.stride() as u32, m.byte_len() as u32, lo, hi]);
    for b in m.bytes(0, m.len()).chunks_exact(4) {
        v.push(u32::from_le_bytes(b.try_into().unwrap()))
    }
    row("shape", v)
}
fn layer(
    format: Format,
    size: [u32; 2],
    layer: u32,
    mip: u32,
    rect: [u32; 4],
    bound: u32,
    len: u32,
    at: u32,
    room: u32,
    whole: bool,
) {
    let a = Array {
        format,
        size,
        layers: 2,
        levels: 3,
    };
    let w = LayerWrite {
        slot: 0,
        array: 0,
        layer,
        mip,
        rect,
        row: at,
    };
    let host = Host { gpu: Gpu { bound } };
    let ok = catch_unwind(|| host.accepts(&a, w, &vec![0; len as usize])).is_ok();
    let mut v = vec![format as u32, size[0], size[1], layer, mip];
    v.extend(rect);
    v.extend([
        at,
        bound,
        len,
        room,
        whole as u32,
        ok as u32,
        widest(host.gpu, &a, whole),
        (format.row_bytes(rect[2]) <= bound as u64) as u32,
    ]);
    if ok {
        v.extend(step(&a, w, room, whole));
    }
    row("layer", v);
}
fn main() {
    queue::traces();
    user_traces();
    for indices in [[6, 2, 3, 0, 1, 4], [65535, 0, 22, 31, 48, 1]] {
        let g = Geometry::new("cached", &[VertexFormat::Float32], vec![0; 65536*4], Some(indices.to_vec()));
        let ranges = [(3, 3), (0, 6), (1, 3), (0, 1), (1, 3), (6, 0), (3, 3), (3, 2), (0, 6), (0, 1), (3, 2), (6, 0)];
        let mut data: Vec<_> = indices.chunks_exact(2).map(|v| v[0] | v[1]<<16).collect();
        data.push(ranges.len() as u32);
        for (first, count) in ranges {
            let hit = g.reaches.borrow().get((first, count)).is_some();
            let (lo, hi) = g.reach(first, count);
            data.extend([first, count, hit as u32, hi, lo]);
        }
        row("cache", data);
    }
    std::panic::set_hook(Box::new(|_| {}));
    for f in [
        Format::R8Unorm,
        Format::Rgba8Unorm,
        Format::Astc4x4Unorm,
        Format::Astc8x8Unorm,
    ] {
        let b = f.block_size().0;
        let size = [3 * b + 1, 3 * b + 1];
        let a = Array {
            format: f,
            size,
            layers: 2,
            levels: 3,
        };
        let rect = [b, b, b + 1 + b, b + 1 + b];
        let mut pixels = vec![123; 16 + 16 * f.bytes_per_block() as usize];
        let rgba = (0..9 * f.bytes_per_block())
            .map(|x| (x + 11) as u8)
            .collect::<Vec<_>>();
        retained(&a, rect, 16, &mut pixels, &rgba);
        for first in [true, false] {
            for at in 0..3 {
                let w = LayerWrite {
                    slot: 0,
                    array: 0,
                    layer: 1,
                    mip: 1,
                    rect,
                    row: at,
                };
                let bytes = upload(&a, w, 3 - at, first, 16, &pixels);
                let mut v = vec![
                    f as u32,
                    b,
                    size[0],
                    at,
                    first as u32,
                    rgba.len() as u32,
                    pixels.len() as u32,
                    bytes.len() as u32,
                ];
                for data in [&rgba, &pixels, &bytes] {
                    for slice in data.chunks(4) {
                        let mut k = [0; 4];
                        k[..slice.len()].copy_from_slice(slice);
                        v.push(u32::from_le_bytes(k))
                    }
                }
                row("pixels", v)
            }
        }
    }
    for kind in 0..4 {
        for a in [
            AddressMode::ClampToEdge,
            AddressMode::Repeat,
            AddressMode::MirrorRepeat,
        ] {
            for f in [Filter::Nearest, Filter::Linear] {
                for m in [Filter::Nearest, Filter::Linear] {
                    for n in [0, 1, 2, 16, 17, 255] {
                        sampler(kind, 0x80000004, f, a, m, n)
                    }
                }
            }
        }
    }
    for t in [
        VertexFormat::Float32,
        VertexFormat::Float32x2,
        VertexFormat::Float32x3,
        VertexFormat::Float32x4,
        VertexFormat::Uint32,
        VertexFormat::Unorm8x4,
    ] {
        for len in [0, 1, 4, 8, 12, 15, 16, 20, 32, 48] {
            let g = catch_unwind(|| Geometry::new("geom", &[t], vec![0; len], None));
            row(
                "layout",
                vec![
                    t as u32,
                    bytes_of(t) as u32,
                    len as u32,
                    g.map_or(0, |g| g.elements),
                ],
            );
        }
    }
    for v in [
        vec![2, 0, 4],
        vec![65535, 2, 3, 254],
        vec![65536, 2, 1, 7, 0],
    ] {
        for first in [0, 1, 2, 3, 4, 5, u32::MAX] {
            for w in [
                &[][..],
                &[0],
                &[0x1234, 0xff],
                &[65535],
                &[65536],
                &[65537],
                &[1, u32::MAX],
            ] {
                shape(first, w, v.clone(), 65537);
            }
        }
    }
    for f in [
        Format::Rgba8Unorm,
        Format::R8Unorm,
        Format::Rgba16Float,
        Format::Astc4x4Unorm,
        Format::Astc8x8Unorm,
        Format::Bc7RgbaUnorm,
    ] {
        let b = f.block_size().0;
        let a = f.bytes_per_block();
        for rect in [
            [0, 0, 13, 11],
            [0, 0, 8, 8],
            [1, 0, 7, 8],
            [0, 1, 12, 10],
            [b, b, 13 - b, 11 - b],
            [0, 0, 0, 8],
            [0, 0, 8, 0],
            [0, 0, 13, 12],
            [0, 0, 14, 11],
            [u32::MAX, 0, 1, 1],
            [0, u32::MAX, 1, 1],
            [0, 0, 1, 1],
        ] {
            let pitch = f.row_bytes(rect[2]) as u32;
            let total = f.block_rows(rect[3]);
            let len = pitch * total;
            for (l, m, bound, n) in [
                (0, 0, 128, len),
                (1, 2, pitch, len),
                (2, 0, 128, len),
                (0, 3, 128, len),
                (0, 0, pitch.saturating_sub(1), len),
                (0, 0, 128, len + 1),
            ] {
                layer(f, [13, 11], l, m, rect, bound, n, 0, pitch, false);
            }
            for room in [0, a, 128] {
                for whole in [true, false] {
                    layer(
                        f,
                        [13, 11],
                        1,
                        1,
                        rect,
                        128,
                        len,
                        total.saturating_sub(1),
                        room,
                        whole,
                    )
                }
            }
        }
    }
}

fn user_traces() {
    let mut seed = 2371u32;
    for j in 0..32 {
        let mut users = WorldUsers::Empty;
        let mut counters = RenderCounters::default();
        let mut v = vec![24];
        for i in 0..24 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut view = seed >> 30;
            if view == 3 || i == 0 { view = u32::MAX; }
            let add = i < 3 || (seed & 1024 != 0 && i < 18);
            let keep = j % 2 == 0 && i < 22;
            if add { users.insert(view, &mut counters); }
            else { users.remove(view, keep, &mut counters); }
            let ids: Vec<_> = users.iter().collect();
            v.extend([view, add as u32, keep as u32, matches!(users, WorldUsers::Many(_)) as u32, ids.len() as u32]);
            v.extend(ids);
        }
        row("users", v);
    }
    for reverse in [false, true] {
        let mut planned = vec![];
        let mut v = vec![12];
        for i in 0..12 {
            let j = if reverse { 11-i } else { i };
            let producer = j % 3;
            let geometry = match j { 4 => u32::MAX, 5 | 7 => 20 + j, _ => j % 2 };
            let live = j != 7;
            let scope = (j == 5).then_some(1);
            v.extend([producer,geometry,live as u32,scope.is_some() as u32]);
            planned.push(vec![Plan{producer:producer as usize, batches:vec![Batch{geometry,scope,live}]}]);
        }
        let drawn = recording(&planned);
        v.push(drawn.len() as u32);
        for (p,g) in drawn { v.extend([g,p]); }
        row("drawn", v);
    }
}
