#![allow(dead_code, unused_imports)]
include!(env!("MODELS"));
mod refusal {
    include!(env!("REFUSAL"));
}
fn emit(name: &str, n: usize, v: &[u8]) {
    println!(
        "{name} {n} {}",
        v.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
}
fn main() {
    let source = include_str!(concat!(env!("GAME_SRC"), "/mesh/src/lib.rs"));
    let wgsl = source
        .split_once("const WGSL: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    emit("gmsh_shader", 1, wgsl.as_bytes());
    std::panic::set_hook(Box::new(|_| {}));
    let mut data = vec![];
    let mut n = 0;
    let mut case = |model: Model| {
        let original = model.clone();
        let result = std::panic::catch_unwind(|| Meshes::new().model(model));
        let code = match result {
            Ok(_) => 0,
            Err(e) => {
                let reason = e.downcast_ref::<String>().unwrap();
                if reason.contains("index past") {
                    2
                } else if reason.contains("has from 1") {
                    3
                } else if reason.contains("whole triangles") {
                    4
                } else {
                    panic!()
                }
            }
        };
        data.push(code);
        for value in [
            original.vertices.len(),
            original.indices.len(),
            original.parts.len(),
        ] {
            data.extend((value as u32).to_le_bytes());
        }
        for v in original.indices {
            data.extend(v.to_le_bytes());
        }
        for part in original.parts {
            data.extend(part.indices.start.to_le_bytes());
            data.extend(part.indices.end.to_le_bytes());
        }
        n += 1;
    };
    for model in models() {
        case(model);
    }
    let mut a = models()[0].clone();
    a.indices[4] = 12;
    case(a);
    for r in [12..24, 12..15, 12..16, 12..12, 12..17, 15..12] {
        let mut m = models()[0].clone();
        m.parts[2].indices = r;
        case(m);
    }
    for n in [0, 1, 256, 257] {
        let mut m = models()[1].clone();
        m.parts.resize(n, m.parts[0].clone());
        case(m);
    }
    let mut seed = 2026u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut m = models()[1].clone();
        m.indices[0] = seed % 7;
        case(m);
    }
    emit("gmsh_models", n, &data);
    use exact_game_core::data::refusal::{Argument, Refusal};
    let mut data = vec![];
    for count in [65536, 65537] {
        let e = std::panic::catch_unwind(|| refusal::model_limit(count, 65536)).unwrap_err();
        let r = e.downcast_ref::<Refusal>().unwrap();
        data.extend(r.code[1..].parse::<u32>().unwrap().to_le_bytes());
        for x in &r.arguments {
            let Argument::Unsigned(v) = x else { panic!() };
            data.extend(v.to_le_bytes());
        }
    }
    emit("gmsh_limit", 2, &data);
    producer();
    extremum();
}
fn words(data: &mut Vec<u8>, row: &[u32]) {
    for w in row {
        data.extend(w.to_le_bytes());
    }
}
fn fields(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
fn producer() {
    let mut data = vec![];
    for model in models() {
        words(
            &mut data,
            &[
                model.vertices.len() as u32,
                model.indices.len() as u32,
                model.parts.len() as u32,
            ],
        );
        for v in model.vertices {
            let p = v.position;
            words(
                &mut data,
                &[
                    p.x.to_bits(),
                    p.y.to_bits(),
                    p.z.to_bits(),
                    u32::from_le_bytes(v.colour),
                ],
            );
        }
        words(&mut data, &model.indices);
        for p in &model.parts {
            words(&mut data, &[p.indices.start, p.indices.end]);
        }
        for p in &model.parts {
            words(&mut data, &fields(p.pose));
            data.extend(p.tint);
        }
    }
    let camera = Camera::new(Pose::IDENTITY, Lens::orthographic(64.));
    let math = exact_game_render_core::ViewMath::of(&camera, [256, 256]);
    words(&mut data, &math.matrix().map(f32::to_bits));
    words(&mut data, &math.viewport());
    let (mut sim, mut view, mut renderer) = shelf(1, None);
    let owner = item(&sim, 0);
    let placed = Pose {
        scale: Vec3::splat(2.),
        ..at(2., 1.)
    };
    for (model, pose, tint, part_id, wash) in [
        (0, placed, [255; 4], 1, [0; 4]),
        (0, placed, [255; 4], 1, RED),
        (0, placed, [255; 4], 1, [0; 4]),
        (1, at(8., 0.), [255; 4], 0, [0; 4]),
        (2, Pose::IDENTITY, [128, 255, 255, 255], 0, [0; 4]),
    ] {
        sim.edit(|w| {
            w.require_mut::<Transform>(owner).0 = pose;
            *w.require_mut::<Item>(owner) = Item {
                model,
                tint: u32::from_le_bytes(tint),
            };
            *w.resource_mut::<Wash>() = Wash {
                part: part_id,
                tint: u32::from_le_bytes(wash),
            };
        });
        let before = renderer.counters();
        renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
        let after = renderer.counters();
        let seen = renderer.report(&sim, &view, 1.);
        let batches = draws(&renderer.frame(&sim, &view, 1., target()));
        words(
            &mut data,
            &[
                model,
                u32::from_le_bytes(tint),
                part_id,
                u32::from_le_bytes(wash),
                seen.seen.len() as u32,
                (after.records_removed - before.records_removed) as u32,
                (after.payloads_written - before.payloads_written) as u32,
            ],
        );
        words(&mut data, &fields(pose));
        for (j, (start, end, base, instances)) in batches.into_iter().enumerate() {
            let v = seen
                .seen
                .iter()
                .find(|s| s.record.words[1] & 65535 == j as u32)
                .unwrap();
            words(&mut data, &[start, end - start, base as u32, instances]);
            words(&mut data, &v.record.words);
            words(&mut data, &v.placed.rect.map(f32::to_bits));
            data.extend(v.placed.depth.to_le_bytes());
            data.extend(v.placed.tint);
        }
    }
    emit("gmsh_producer", 5, &data);
}

include!("scene.rs");
fn extremum() {
    let mut out = Vec::new();
    let model = triangle(0);
    words(&mut out, &[3, 3, 1]);
    for v in &model.vertices {
        let p = v.position;
        words(
            &mut out,
            &[
                p.x.to_bits(),
                p.y.to_bits(),
                p.z.to_bits(),
                u32::from_le_bytes(v.colour),
            ],
        );
    }
    words(&mut out, &model.indices);
    words(&mut out, &[0, 3]);
    words(&mut out, &fields(Pose::IDENTITY));
    out.extend(model.parts[0].tint);
    let camera = Camera::new(Pose::IDENTITY, Lens::orthographic(64.));
    let math = exact_game_render_core::ViewMath::of(&camera, [256, 256]);
    words(&mut out, &math.matrix().map(f32::to_bits));
    words(&mut out, &math.viewport());
    let seen = original_triangle(model, u32::from_le_bytes([217, 255, 255, 255]), 0);
    assert_eq!(&seen[23..27], &[88., 108., 144., 208.].map(f32::to_bits));
    assert_eq!(seen[28] & 255, 15);
    words(&mut out, &seen);
    emit("gmsh_extremum", 1, &out);
}
