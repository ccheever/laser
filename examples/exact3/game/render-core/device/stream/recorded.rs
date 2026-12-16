// Replay the shader command in the original position among real commands.
// The Rust device supplies the other commands and the original arena inputs.
include!("binding/module.rs");
use exact_gpu_device::{self as gpu, Command, Frame};
use std::{env, fs};
const HANDLE_BASE: u32 = 1 << 20;

fn main() {
    for (i, p) in env::args().skip(1).enumerate() {
        let expected = fs::read(p).unwrap();
        let f = gpu::decode(&expected).unwrap();
        assert_eq!(gpu::encode(&f), expected);
        let mut live = vec![];
        f.encode_live(&mut live);
        let mut commands = vec![0; expected.len() - 32 - f.bytes.len()];
        let mut bytes = vec![0; f.bytes.len()];
        let mut stream = GdStream::default();
        let mut handles = GdHandles {
            generation: 1,
            next: HANDLE_BASE,
            used: 0,
            staged: 0,
        };
        let mut rows = [GdHandleSlot::default(); 3];
        let mut shader = GdHandle::default();
        let mut source = vec![];
        let mut at = 0;
        for (j, c) in f.commands.iter().enumerate() {
            let used = stream.used as usize;
            if let Command::CreateShaderModule(h, range, caps) = c {
                // All four module frames have four prior creations and
                // an empty arena. Fail if this fixture contract changes.
                assert_eq!((j, range.offset, source.len()), (4, 0, 0));
                assert_eq!(*caps, gpu::Capabilities::default());
                handles.next += j as u32;
                source = gpu::arena(&f, *range).unwrap().to_vec();
                at = used;
                for (cap, arena, code) in [
                    (used + 23, bytes.len(), 112),
                    (commands.len(), source.len() - 1, 113),
                ] {
                    let before = (
                        handles,
                        rows,
                        stream,
                        shader,
                        commands.clone(),
                        bytes.clone(),
                    );
                    assert_eq!(
                        rc_module_push(
                            &mut handles,
                            &mut rows,
                            &mut stream,
                            &mut commands[..cap],
                            &mut bytes[..arena],
                            &source,
                            &[],
                            false,
                            &mut shader
                        )
                        .unwrap(),
                        code
                    );
                    assert_eq!(
                        (handles, rows, stream, shader, &commands, &bytes),
                        (before.0, before.1, before.2, before.3, &before.4, &before.5)
                    );
                }
                assert_eq!(
                    rc_module_push(
                        &mut handles,
                        &mut rows,
                        &mut stream,
                        &mut commands,
                        &mut bytes,
                        &source,
                        &[],
                        false,
                        &mut shader
                    )
                    .unwrap(),
                    0
                );
                assert_eq!(
                    (shader.kind, shader.index, shader.generation),
                    (4, h.index, h.generation)
                );
                assert_eq!(stream.used as usize, at + 24);
                assert_eq!(stream.arena, range.length);
                assert_eq!(stream.commands, j as u64 + 1);
            } else {
                assert!(!matches!(c, Command::CreateBakedShaderModule(..)));
                let packet = gpu::encode(&Frame {
                    commands: vec![c.clone()],
                    bytes: vec![],
                });
                let body = &packet[16..packet.len() - 16];
                commands[used..used + body.len()].copy_from_slice(body);
                stream.commands += 1;
                stream.used += body.len() as u32;
            }
        }
        assert_eq!(stream.used as usize, commands.len());
        bytes[source.len()..].copy_from_slice(&f.bytes[source.len()..]);
        stream.arena = bytes.len() as u32;
        for (fast, oracle) in [(false, &expected), (true, &live)] {
            let mut snapshot = stream;
            let mut dst = vec![0; oracle.len()];
            assert_eq!(
                rc_module_frame(&mut snapshot, &commands, &bytes, &mut dst, fast).unwrap(),
                0
            );
            assert_eq!(&dst, oracle);
            if fast {
                stream = snapshot;
            }
        }
        assert!(rc_module_decide(&mut handles, &mut rows, &mut stream, true).unwrap());
        assert_eq!(handles.used, (!source.is_empty()) as u32);
        assert_eq!(handles.staged, 0);
        // Omit the generated command and its source from Wasm's starting
        // buffers. Wasm must fill those regions independently.
        if !source.is_empty() {
            commands[at..at + 24].fill(0);
            bytes[..source.len()].fill(0);
        }
        fs::write(format!("{i}.commands"), &commands).unwrap();
        fs::write(format!("{i}.arena"), &bytes).unwrap();
        fs::write(format!("{i}.source"), &source).unwrap();
        fs::write(format!("{i}.live"), live).unwrap();
        println!("{i} {} {at} {}", stream.commands, source.len());
    }
}
