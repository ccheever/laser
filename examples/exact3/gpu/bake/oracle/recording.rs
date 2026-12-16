use exact_gpu_bake::rewrite_frames_source_only;
use exact_gpu_device::*;

pub fn vectors() {
    let wgsl = b"@vertex fn vs()->@builtin(position) vec4f {return vec4f();}";
    let n = wgsl.len() as u32;
    for ranges in [
        vec![4, 4, 10, 4, 9, 4, 8, 4, 4, 4],
        vec![0, n, 1, 0, 0, 2, n, 0],
        vec![n, 0, 2, 2, 3, 4, 20, 1],
        vec![n, 1],
        vec![u32::MAX, 5],
        vec![n + 1, 0],
        vec![],
    ] {
        let mut commands = vec![Command::CreateShaderModule(
            Handle::new(0, 1),
            ByteRange {
                offset: 0,
                length: n,
            },
            Capabilities::default(),
        )];
        for pair in ranges.chunks_exact(2) {
            commands.push(Command::WriteBuffer {
                buffer: Handle::new(0, 1),
                offset: 0,
                bytes: ByteRange {
                    offset: pair[0],
                    length: pair[1],
                },
            });
        }
        let input = Frame {
            commands,
            bytes: wgsl.to_vec(),
        };
        let mut output = vec![];
        let mut bytes = vec![];
        let code = match rewrite_frames_source_only(&[input]) {
            Ok((frames, _)) => {
                for cmd in &frames[0].commands {
                    if let Command::WriteBuffer { bytes, .. } = cmd {
                        output.extend([bytes.offset, bytes.length]);
                    }
                }
                bytes = frames[0].bytes.clone();
                bytes.len() as u64
            }
            Err(e) => {
                assert_eq!(
                    e,
                    "byte range outside arena; fix: append bytes before naming them"
                );
                1u64 << 32
            }
        };
        println!(
            "compact {} {} {} {} {}",
            super::hex(wgsl),
            super::list(&ranges),
            code,
            super::list(&output),
            super::hex(&bytes)
        );
    }
}
