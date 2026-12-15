//! Answer the collected requests using the pinned, uninstrumented Rust library.
use exact_game_host::*;
use exact_gpu_device::{Capabilities, SubmissionId};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::num::NonZeroU32;
#[path = "stamps/mod.rs"]
mod stamps;

fn u32_at(s: &[u8]) -> u32 {
    u32::from_le_bytes(s[..4].try_into().unwrap())
}
fn word(s: &[u8]) -> u64 {
    u64::from_le_bytes(s[..8].try_into().unwrap())
}
fn pop<'a>(s: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (a, b) = s.split_at(n);
    *s = b;
    a
}
fn code(e: Refusal) -> u8 {
    match e.0.as_str() {
        "tick failed; retire the world" => 1,
        "input queue full; retry after a tick" => 2,
        "input queue full; discard the stale physical sample" => 3,
        "post bytes full; shorten or retry after a tick" => 4,
        "invalid pending input; set the envelope aside" => 5,
        "callback" => 6,
        _ => panic!("{e:?}"),
    }
}
fn level(x: u64) -> Level {
    [Level::Nominal, Level::Fair, Level::Serious, Level::Critical][x as usize]
}
fn scale(x: u64) -> RenderScale {
    use RenderScale::*;
    [Min, Low, Medium, High, Full][x as usize]
}
fn f(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
type InputLine = (u8, u64, u64, u64, Vec<u8>);
fn answer(lines: Vec<InputLine>) -> Vec<u8> {
    let mut q = InputQueue::<u64>::default();
    let mut r = Record::<u64>::default();
    let mut fields = 0;
    let mut previous = String::new();
    let mut ledger = stamps::Stamps::default();
    let mut stream = vec![];
    for (op, a, b, c, data) in lines {
        let mut out = vec![];
        let text = || std::str::from_utf8(&data).unwrap();
        let hz = || NonZeroU32::new(b as u32).unwrap();
        let at = HostTime(a);
        let k = (b >> 32) as u8;
        let floats = || {
            data.chunks_exact(4)
                .map(|p| f32::from_bits(u32_at(p)))
                .collect::<Vec<_>>()
        };
        match op {
            0..=9 => {
                out.resize(6, 0);
                let result = match op {
                    0 => q.admit(Input::Device { at, event: b }),
                    1 => q.admit(Input::Post { at, text: text() }),
                    2 | 3 => q.admit(Input::Focus {
                        at,
                        focused: op == 3,
                    }),
                    4 => q.admit_released(at, b),
                    5 => {
                        let i = Cell::new(0);
                        q.release_devices(|_| {
                            let j = i.get();
                            i.set(j + 1);
                            j == a && b != 0
                        });
                        Ok(())
                    }
                    6 => q.snapshot().map(|bytes| out.extend(bytes)),
                    7 => InputQueue::restore(&data).map(|t| q = t),
                    8 => {
                        let tick = Cell::new(0);
                        out.extend([0, 0]);
                        let result = q.run_until(
                            at,
                            hz(),
                            k,
                            |i, msg| {
                                tick.set(i);
                                out.extend([i, msg.len() as u8]);
                                for (s, m) in msg {
                                    out.extend(s.0.to_le_bytes());
                                    match m {
                                        Message::Device { event, released } => {
                                            out.extend([0, *released as u8]);
                                            out.extend(event.to_le_bytes())
                                        }
                                        Message::Post(t) => {
                                            out.push(1);
                                            out.extend((t.len() as u32).to_le_bytes());
                                            out.extend(t.as_bytes())
                                        }
                                        Message::Focus(b) => out.push(2 + *b as u8),
                                    }
                                }
                                if i as u32 == c as u32 {
                                    Err(Refusal("callback".into()))
                                } else {
                                    Ok(())
                                }
                            },
                            || tick.get() as u64 == c >> 32,
                        );
                        let (n, err) = match result {
                            Ok(n) => (n, Ok(())),
                            Err(e) => (e.inputs, Err(e.why)),
                        };
                        out[6] = n.admitted as u8;
                        out[7] = n.clamped as u8;
                        err
                    }
                    _ => Ok(()),
                };
                out[0] = result.err().map_or(0, code);
                let used = q.occupancy();
                assert_eq!(q.is_empty(), used.entries == 0);
                out[1] = used.entries as u8;
                out[2..6].copy_from_slice(&(used.post_bytes as u32).to_le_bytes());
            }
            10 => {
                let (o, t) = Origin::read(text());
                out.push(o as u8);
                out.extend(((data.len() - t.len()) as u32).to_le_bytes());
            }
            11 => {
                let mut pixels = data.clone();
                let format = [
                    Format::Rgba8Unorm,
                    Format::Rgba8UnormSrgb,
                    Format::Bgra8Unorm,
                    Format::Bgra8UnormSrgb,
                ][a as usize];
                let result = rgba_readback(format, &mut pixels);
                if let Err(e) = &result {
                    assert_eq!(e.0, "supply whole RGBA8 or BGRA8 unorm pixels")
                }
                out.push(result.is_ok() as u8);
                out.extend(pixels);
            }
            12 => {
                let p = place(at, hz(), k, HostTime(c));
                out.extend(
                    p.map_or(0, |p| p.offset as u32 + 256 * p.clamped as u32)
                        .to_le_bytes(),
                );
            }
            13 => {
                let d = floats();
                let p = project_world_anchor(
                    a as u32,
                    d[..3].try_into().unwrap(),
                    d[3..19].try_into().unwrap(),
                    d[19..].try_into().unwrap(),
                );
                for x in [
                    p.id,
                    f(p.screen_x),
                    f(p.screen_y),
                    f(p.depth),
                    p.visible as u32,
                ] {
                    out.extend(x.to_le_bytes());
                }
            }
            14 => {
                let d = floats();
                let v = ViewFacts {
                    points: [d[0], d[1]],
                    scale: d[2],
                    safe: d[3..].try_into().unwrap(),
                };
                let res = if a == 5 {
                    v.pixels().map(|p| (v, p))
                } else {
                    scale(a).scale_view_facts(v)
                };
                match res {
                    Ok((v, p)) => {
                        out.push(1);
                        for x in p {
                            out.extend(x.to_le_bytes())
                        }
                        for x in v.points.into_iter().chain([v.scale]).chain(v.safe) {
                            out.extend(f(x).to_le_bytes())
                        }
                    }
                    Err(e) => {
                        assert_eq!(e.0,"supply finite positive view extents and scale, 1 to 8192 pixels per side and nonnegative insets");
                        out.push(0)
                    }
                }
            }
            15 => {
                out.push(RenderScale::from_factor(f32::from_bits(a as u32)).map_or(5, |s| s as u8))
            }
            16 => out.push(RenderScale::from_thermal(level(a)) as u8),
            17 => out.extend(
                pressure_max_hz(level(a), level(b), (c as u32).try_into().unwrap())
                    .get()
                    .to_le_bytes(),
            ),
            18 => {
                let d = floats();
                let t = AnchorTable::project_all(
                    a,
                    [(b as u32, d[..3].try_into().unwrap())],
                    d[3..19].try_into().unwrap(),
                    d[19..].try_into().unwrap(),
                );
                out.extend(t.frame_index.to_le_bytes());
                let p = t.get(b as u32).unwrap();
                for x in [
                    p.id,
                    f(p.screen_x),
                    f(p.screen_y),
                    f(p.depth),
                    p.visible as u32,
                ] {
                    out.extend(x.to_le_bytes());
                }
            }
            19 => {
                let mut attempt = 0;
                let res = negotiate_capabilities(
                    Capabilities(a as u32),
                    Capabilities(b as u32),
                    |mask| {
                        attempt += 1;
                        out.extend(mask.0.to_le_bytes());
                        if attempt <= c {
                            Err(attempt)
                        } else {
                            Ok(mask)
                        }
                    },
                );
                out.push(res.err().unwrap_or(0) as u8);
            }
            20 => r.whole(),
            21 => {
                let key = fields + a;
                let (name, mut chunks) = data.split_at(c as usize);
                let name = std::str::from_utf8(name).unwrap();
                let mut calls = 0;
                let result = r.write(key, name, &mut previous, |w| {
                    calls += 1;
                    while !chunks.is_empty() {
                        let n = u32_at(pop(&mut chunks, 4)) as usize;
                        let part = std::str::from_utf8(pop(&mut chunks, n)).unwrap();
                        let _ = w.write_str(part);
                    }
                    if b != 0 {
                        Err(std::fmt::Error)
                    } else {
                        Ok(())
                    }
                });
                out.push(calls);
                let seq = match result {
                    Ok(Some(s)) => {
                        fields = key;
                        s
                    }
                    Ok(None) => 0,
                    Err(e) => {
                        assert_eq!(
                            e.0,
                            format!("{name} exceeds the record bound; shorten its value")
                        );
                        u64::MAX
                    }
                };
                out.extend(seq.to_le_bytes());
                out.extend(previous.as_bytes());
            }
            30 => {
                ledger.accepted.push_back(at);
                ledger.admitted(1);
            }
            31 => ledger.picture(SubmissionId(a), b as u32),
            32 => {
                let mut pairs = Vec::new();
                let ok = ledger.reply(
                    SubmissionId(a),
                    (c & 1 != 0).then_some(HostTime(b)),
                    c & 2 != 0,
                    &mut pairs,
                );
                out.push(ok as u8);
                for (s, t) in pairs {
                    out.extend(s.0.to_le_bytes());
                    out.extend(t.0.to_le_bytes());
                }
            }
            33 => ledger.retire(),
            _ => unreachable!(),
        }
        stream.push(op);
        for x in [a, b, c] {
            stream.extend(x.to_le_bytes())
        }
        stream.extend((data.len() as u32).to_le_bytes());
        stream.extend((out.len() as u32).to_le_bytes());
        stream.extend(data);
        stream.extend(out);
    }
    stream
}
fn main() {
    let inputs = fs::read("inputs").unwrap();
    let mut input = &inputs[..];
    let mut groups = BTreeMap::<String, Vec<InputLine>>::new();
    let mut cases = std::collections::BTreeSet::new();
    let mut count = 0;
    while !input.is_empty() {
        let n = u32_at(pop(&mut input, 4)) as usize;
        let key = std::str::from_utf8(pop(&mut input, n)).unwrap();
        cases.insert(key.split_once(':').unwrap().1.rsplit_once(':').unwrap().0);
        let op = pop(&mut input, 1)[0];
        let [a, b, c] = std::array::from_fn(|_| word(pop(&mut input, 8)));
        let n = u32_at(pop(&mut input, 4)) as usize;
        let data = pop(&mut input, n).to_vec();
        let key = if key.ends_with(":0") {
            format!("pure{count}")
        } else {
            key.split_once(':').unwrap().1.to_string()
        };
        groups.entry(key).or_default().push((op, a, b, c, data));
        count += 1;
    }
    assert_eq!(cases.len(), 125);
    fs::write(
        "cases.txt",
        cases.into_iter().collect::<Vec<_>>().join("\n") + "\n",
    )
    .unwrap();
    let mut seed = 0x9ca090a128u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let mut more = vec![];
    for i in 0..64 {
        let x = random();
        more.push(
            vec![(
                12,
                x,
                ((i as u64 * 4) << 32) | ((random() as u32 | 1) as u64),
                random(),
            )]
            .into_iter()
            .map(|(op, a, b, c)| (op, a, b, c, vec![]))
            .collect(),
        );
        more.push(vec![
            (15, random() >> 32, 0, 0, vec![]),
            (19, x & 255, random() & 255, i % 3, vec![]),
            (
                13,
                i,
                0,
                0,
                (0..21)
                    .flat_map(|_| ((random() as i32 as f32) / 1e9).to_le_bytes())
                    .collect(),
            ),
            (
                14,
                i % 5,
                0,
                0,
                [1.5f32, 10., 1., 0., 0., 0., 0.]
                    .into_iter()
                    .flat_map(f32::to_le_bytes)
                    .collect(),
            ),
        ]);
        more.push(vec![
            (1, 12, 0, 0, b"z".to_vec()),
            (0, 0, x, 0, vec![]),
            (8, 20, 100000000 | (2 << 32), 1 << 32, vec![]),
            (6, 0, 0, 0, vec![]),
            (8, 30, 60 | (1 << 32), 0, vec![]),
        ]);
    }
    for raw in [
        vec![0, 0],
        vec![1, 1, 0, 0, 0, 255],
        vec![193, 255, 255, 255, 255],
        vec![],
    ] {
        more.push(vec![(7, 0, 0, 0, raw)]);
    }
    // Independent audit. Each script starts with a fresh owner.
    more.push(vec![(10, 0, 0, 0, b"\x01origin:\x01".to_vec())]);
    more.push(vec![(10, 0, 0, 0, b"\x01Origin:tool\x01body".to_vec())]);
    let mut gains = vec![(3, 0, 0, 0, vec![]); 65];
    gains.push((2, 0, 0, 0, vec![]));
    more.push(gains);
    let bytes = |xs: &[f32]| {
        xs.iter()
            .copied()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>()
    };
    let mut projection = [0.; 21];
    for i in [3, 8, 13] {
        projection[i] = 1.;
    }
    projection[19] = 1280.;
    projection[20] = 800.;
    let eps = 1e-5f32.to_bits();
    for bits in [eps - 1, eps, eps + 1, 1.0000001e-5f32.to_bits()] {
        projection[18] = f32::from_bits(bits);
        more.push(vec![(13, 7, 0, 0, bytes(&projection))]);
    }
    // The last in-window numerator, first clamped age, and a product
    // that would wrap to zero if the pre-multiplication guard were lost.
    for (age, hz) in [(999_999_999, 1), (1_000_000_000, 1), (1u64 << 63, 2)] {
        more.push(vec![(12, age, (1u64 << 32) | hz, 0, vec![])]);
    }
    // Each face is closed. Move only that coordinate to the next
    // representable position beyond it, keeping the other five bounds valid.
    for w in [1.0f32, 1.0000001e-5f32] {
        projection[18] = w;
        for corner in [[w, w, w], [-w, -w, 0.]] {
            projection[..3].copy_from_slice(&corner);
            more.push(vec![(13, 7, 0, 0, bytes(&projection))]);
        }
        for axis in 0..3 {
            let lower = if axis == 2 { 0. } else { -w };
            for bound in [lower, w] {
                for value in [bound.next_down(), bound, bound.next_up()] {
                    projection[..3].copy_from_slice(&[0., 0., w * 0.5]);
                    projection[axis] = value;
                    more.push(vec![(13, 7, 0, 0, bytes(&projection))]);
                }
            }
        }
    }
    for i in 3..7 {
        for value in [f32::INFINITY, f32::NAN, -1., -0.] {
            let mut view = [390., 844., 2., 1., 1., 1., 1.];
            view[i] = value;
            more.push(vec![(14, 5, 0, 0, bytes(&view))]);
        }
    }
    // Thin viewports exercise both dimensions of the one- and two-pixel
    // floors, including a raised scale capped by the surface scale.
    for side in [0.5f32, 1.0, 1.2, 1.5, 1.75, 2.0, 2.5, 4.5, 8192.5] {
        for edge in [side.next_down(), side, side.next_up()] {
            for (x, y) in [(edge, 10.), (10., edge), (edge, edge)] {
                for tier in [0, 5] {
                    more.push(vec![(14, tier, 0, 0, bytes(&[x, y, 1., 0., 0., 0., 0.]))]);
                }
            }
        }
    }
    for (x, y, scale) in [
        (0., 1., 1.),
        (1., 0., 1.),
        (1., 1., 0.),
        (-1., -2., -3.),
        (-1., -1., 1.),
        (-1., 1., -1.),
        (1., -1., -1.),
    ] {
        more.push(vec![(14, 5, 0, 0, bytes(&[x, y, scale, 0., 0., 0., 0.]))]);
    }
    for threshold in [0.575f32, 0.70, 0.80, 0.925, 1.0] {
        let bits = threshold.to_bits();
        for n in bits - 1..=bits + 1 {
            more.push(vec![(15, n.into(), 0, 0, vec![])]);
        }
    }
    more.push(vec![(7, 0, 0, 0, vec![1, 255, 255, 255, 255])]);
    more.push(vec![(14, 0, 0, 0, bytes(&[1.5, 10., 1., 0., 0., 0., 0.]))]);
    more.push(vec![
        (1, 10, 0, 0, b"first".to_vec()),
        (4, 20, 42, 0, vec![]),
        (8, 20, 100000000 | (2 << 32), 1 << 32, vec![]),
        (8, 20, 100000000 | (1 << 32), 0, vec![]),
    ]);
    let extra: usize = more.iter().map(Vec::len).sum();
    let mut vectors = vec![];
    let mut seen = std::collections::BTreeSet::new();
    for g in groups.into_values().chain(more) {
        let stream = answer(g);
        seen.insert(stream);
    }
    // Process identifiers change across runs. Sort by the answered bytes.
    for stream in &seen {
        vectors.extend((stream.len() as u32).to_le_bytes());
        vectors.extend(stream);
    }
    fs::write("answers", vectors).unwrap();
    println!(
        "{count} fixture operations, {extra} additional operations, {} distinct scripts",
        seen.len()
    );
}
