// Replay the requests and exact submissions from the original scenes
// in a separate process containing only the pinned grid implementation.
fn unpack(w: &[u32]) -> FrameAt {
    let f = |i: usize| f32::from_bits(w[i]);
    let v = |i| Vec3::new(f(i), f(i + 1), f(i + 2));
    let lens = match w[0] {
        1 => Lens::perspective(f(1), f(2)),
        2 => Lens::orthographic(f(1)),
        _ => unreachable!(),
    };
    let pose = Pose {
        translation: v(7),
        rotation: Quat {
            x: f(10),
            y: f(11),
            z: f(12),
            w: f(13),
        },
        scale: v(14),
    };
    frame(lens.with_shift(Vec2::new(f(3), f(4))), pose, [w[5], w[6]])
}
fn unpack_lights(w: &[u32]) -> Vec<Light> {
    assert_eq!(w.len() % 16, 0);
    w.chunks_exact(16)
        .map(|row| Light {
            data: <[u32; 16]>::try_from(row).unwrap().map(f32::from_bits),
        })
        .collect()
}
fn live(path: &str) {
    use std::io::{BufRead, BufReader, Read};
    let mut input = BufReader::new(std::fs::File::open(path).unwrap());
    let mut grids = std::collections::HashMap::new();
    let (mut frames, mut selections, mut writes, mut bytes) = (0, 0, 0, 0u64);
    while !input.fill_buf().unwrap().is_empty() {
        let mut size = [0; 4];
        input.read_exact(&mut size).unwrap();
        let mut buf = vec![0; u32::from_le_bytes(size) as usize * 4];
        input.read_exact(&mut buf).unwrap();
        let r = buf
            .chunks_exact(4)
            .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
            .collect::<Vec<_>>();
        let id = r[0];
        if r.len() == 1 {
            grids.remove(&id);
            continue;
        }
        if id == 0 {
            let at = unpack(&r[2..19]);
            let end = 19 + r[1] as usize;
            let inputs = unpack_lights(&r[19..end]);
            let mut sorted = inputs.clone();
            nearest(&at, &mut sorted);
            assert_eq!(sorted.len(), r.len() - end);
            for (light, &slot) in sorted.iter().zip(&r[end..]) {
                assert_eq!(
                    light.data.map(f32::to_bits),
                    inputs[slot as usize].data.map(f32::to_bits)
                );
            }
            selections += 1;
            continue;
        }
        let grid = grids.entry(id).or_insert_with(Grid::new);
        let at = unpack(&r[3..20]);
        let splits = <[u32; 4]>::try_from(&r[20..24])
            .unwrap()
            .map(f32::from_bits);
        let end = 24 + r[2] as usize;
        let lights = unpack_lights(&r[24..end]);
        let (mut commands, mut payload) = (Vec::new(), Vec::new());
        grid.update(
            &at,
            lights,
            splits,
            &mut FrameData {
                commands: &mut commands,
                payload: &mut payload,
            },
            r[1] != 0,
        );
        let w = grid.work;
        assert_eq!(
            &[
                w.visited,
                w.reached,
                w.written,
                w.bytes,
                w.candidates,
                w.allocations,
                w.writes
            ]
            .map(|v| v as u32),
            &r[end..end + 7],
            "counts frame {frames}"
        );
        assert_eq!(commands.len(), 3 * r[end + 7] as usize);
        let start = end + 9;
        let boundary = start + commands.len();
        assert_eq!(commands, &r[start..boundary], "writes frame {frames}");
        assert_eq!(payload, &r[boundary..], "bytes frame {frames}");
        assert_eq!(overflow(grid, &commands), r[end + 8]);
        frames += 1;
        writes += commands.len() / 3;
        bytes += w.bytes;
    }
    assert!(frames > 0 && writes > 0);
    println!("{frames} {selections} {writes} {bytes}");
}
