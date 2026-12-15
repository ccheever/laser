use exact_gpu_device::*;
use exact_gpu_painter::*;
use std::io::Write;
include!(concat!(env!("S"), "/scene_import.rs"));
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut cases = scenes::scenes();
    cases.extend(scenes::base());
    let mut inputs = cases
        .into_iter()
        .map(|(name, l)| (name, l, 64, 64, 0))
        .collect::<Vec<_>>();
    let (a, b) = eviction();
    let mut combined = glyph_scene();
    combined.blur_rect(0, 0, 96, 48, 3., Some(rgba(20, 40, 80, 64)));
    let mut pre = blur_scene(None);
    pre.0.pop();
    inputs.extend([
        ("exgl", glyph_scene(), 96, 48, 0),
        ("pair-a", a, 128, 80, 0),
        ("pair-b", b, 128, 80, 0),
        ("pre", pre, 160, 160, 0),
        ("blur", blur_scene(None), 160, 160, 0),
        ("bgra", combined.clone(), 96, 48, 0),
        ("rgba", combined, 96, 48, 3),
        ("repeat", repeated(), 128, 128, 1),
        ("rounded", rounded(), 96, 48, 0),
        ("clipped", clipped(), 96, 48, 2),
        ("masked", masked(), 160, 160, 0),
    ]);
    for (i, (name, list, w, height, mode)) in inputs.into_iter().enumerate() {
        let mut h = Painter::new(ShaderKey([1; 32]), 16, SubmissionId(10))
            .with_destination(ShaderKey([2; 32]))
            .with_glyph_shader(ShaderKey([3; 32]))
            .with_blur_shader(ShaderKey([4; 32]))
            .with_target_format(if mode == 3 {
                Format::Rgba8Unorm
            } else {
                Format::Bgra8Unorm
            });
        let rasterizer: &mut dyn GlyphRasterizer = match mode {
            1 => &mut BlockRasterizer,
            2 => &mut SolidGlyphRasterizer,
            _ => &mut SyntheticRasterizer,
        };
        let mut job = Replay::new_with_rasterizer(
            Handle::new(1, 1),
            Handle::new(1, 1),
            w,
            height,
            &list,
            rasterizer,
        );
        let mut file = std::fs::File::create(format!("{dir}/{i}.bin")).unwrap();
        for n in 0..100 {
            let mut f = Frame {
                bytes: vec![],
                commands: vec![],
            };
            let (progress, id) = h.encode_step(1, &mut job, &mut f).unwrap();
            if progress == Progress::Complete {
                println!("{i} {name} {n}");
                break;
            }
            let sub = id.unwrap();
            let wire = encode(&f);
            file.write_all(&(wire.len() as u64).to_le_bytes()).unwrap();
            file.write_all(&wire).unwrap();
            h.observe_replies([
                Reply {
                    submission: sub,
                    generation: 1,
                    body: ReplyBody::Committed,
                },
                Reply {
                    submission: sub,
                    generation: 1,
                    body: ReplyBody::Readback {
                        id: sub.0,
                        width: 1,
                        height: 1,
                        format: Format::R8Unorm,
                        bytes: vec![0],
                    },
                },
            ])
            .unwrap();
            assert!(n < 99);
        }
    }
}
