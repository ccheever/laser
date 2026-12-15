use exact_gpu_device::{Format, Frame, Handle, Reply, ReplyBody, ShaderKey, SubmissionId, encode};
use exact_gpu_painter::*;
use std::io::Write;

// Run one submission with and without a dependent halo copy. Rotate every
// channel through the exact bit patterns independently of sigma and alpha.
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let floats = [
        0u32, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00001, 1, 0x3f800000, 0x3e800000,
    ];
    let mut seed = 0x75ed63f1u32;
    for i in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut p = Painter::new(ShaderKey([1; 32]), 16, SubmissionId(10))
            .with_destination(ShaderKey([2; 32]))
            .with_blur_shader(ShaderKey([3; 32]));
        let mut list = PaintList::default();
        let size = [32u32, 63, 64, 127, 128, 129, 160, 256][i / 8 % 8];
        let tint = Color {
            r: seed as u8,
            g: (seed >> 8) as u8,
            b: (seed >> 16) as u8,
            a: 200,
        };
        let shape = Path::rect(1.25, 2., 18., 11.);
        list.0.push(PainterCommand::Fill {
            path: shape.clone(),
            rule: FillRule::NonZero,
            transform: Transform::identity(),
            color: tint,
            alpha: f32::from_bits(floats[i % 8]),
            op: CompositeOp::SourceOver,
        });
        let colors = std::array::from_fn(|j| f32::from_bits(floats[(i + j) % 8]));
        list.0.push(PainterCommand::Draw {
            path: shape.clone().into(),
            rule: FillRule::NonZero,
            ink: Ink::Solid(colors),
            op: CompositeOp::SourceOver,
        });
        list.0.push(PainterCommand::Draw {
            path: shape.into(),
            rule: FillRule::NonZero,
            ink: Ink::Floored([1, 4, 11, (seed >> 24) as u8]),
            op: CompositeOp::SourceOver,
        });
        let sigma = if i < 64 {
            f32::from_bits(floats[i / 8])
        } else {
            [0.25, 0.5, 1.0, 2.0][i % 4]
        };
        list.blur_rect(0, 0, size, size, sigma, (seed & 2 == 0).then_some(tint));
        let mut job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), size, size, &list);
        let mut frame = Frame {
            bytes: vec![],
            commands: vec![],
        };
        let outcome = p.encode_step(1, &mut job, &mut frame);
        let mut file = std::fs::File::create(format!("{dir}/{i}.bin")).unwrap();
        writeln!(file, "{outcome:?}").unwrap();
        file.write_all(&encode(&frame)).unwrap();
        let foreign = Reply {
            submission: SubmissionId(1234),
            generation: 1,
            body: ReplyBody::BufferReadback {
                id: seed.into(),
                bytes: vec![seed as u8; i],
            },
        };
        p.observe_replies([foreign.clone()]).unwrap();
        if let Ok((_, Some(sub))) = outcome {
            p.observe_replies([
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
        }
        assert_eq!(p.take_other_replies(), vec![foreign]);
        writeln!(file, "{} {}", p.can_encode(), p.charged_bytes()).unwrap();
    }
}
