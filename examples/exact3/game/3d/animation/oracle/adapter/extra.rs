#[path = "tests/palette_work/mod.rs"]
mod palette_work;
#[path = "tests/socket_scene/mod.rs"]
mod socket_scene;
use g3_native as k;
use socket_scene::animation_scene;
include!("animation_browser.rs");

#[test]
fn animated_browser() {
    let frames = socket_scene::frames();
    let wire: Vec<_> = frames.iter().map(exact_gpu_device::encode).collect();
    let bytes = browser(&frames);
    assert_eq!(wire.len(), 2);
    let n = wire.iter().map(Vec::len).max().unwrap();
    let mut dst = vec![0; bytes.len()];
    let q = k::g3_model_frames(
        &wire[0],
        &wire[1],
        &mut vec![0; 2 * n + 1024],
        &mut vec![0; n],
        &mut dst,
    )
    .unwrap();
    assert_eq!(
        (q.status, q.detail as usize, q.completed),
        (0, bytes.len(), 2)
    );
    assert_eq!(dst, bytes);
}

fn run_cpu(loops: u32) -> u32 {
    let (sim, view, mut renderer, _) = socket_scene::setup_record(
        socket_scene::Args {
            count: 64,
            playing: 64,
            crowd: true,
            ..Default::default()
        },
        animation_scene::unhex(include_str!("tests/crowd.hex")),
    );
    let (mut warm, mut n, mut total, mut produced) = (false, 0, 0, 0);
    loop {
        let request = k::g3_animation_cpu(loops, n, total, produced, warm).unwrap();
        total = request.completed as u32;
        if request.detail == 0 {
            return total;
        }
        let create = request.detail == 1;
        let frame = animation_scene::frame(
            &sim,
            &view,
            &mut renderer,
            f32::from_bits(request.remaining as u32),
            create,
        );
        if create {
            warm = true;
        } else {
            produced = frame.bytes.len() as u32;
            n += 1;
        }
    }
}
#[test]
fn animated_cpu() {
    for loops in [0, 1, 4] {
        assert_eq!(run_cpu(loops), socket_scene::benchmark(loops));
    }
}

#[test]
fn animated_stages() {
    let raw = animation_scene::unhex(include_str!("tests/crowd.hex"));
    for (stage, frames) in [(0, 0), (0, 4), (0, 1000), (1, 2), (1, 66), (2, 3)] {
        let q = k::g3_palette_stage_size(stage).unwrap();
        let mut device = vec![0x55; q.completed as usize];
        let mut commands = vec![u32::MAX; q.detail as usize];
        let mut storage = vec![0.; q.remaining as usize];
        let (poses, tail) = storage.split_at_mut(40960);
        let (worlds, tail) = tail.split_at_mut(49152);
        let (palette, sockets) = tail.split_at_mut(49152);
        let v = k::g3_palette_work(
            &raw,
            stage,
            frames,
            poses,
            worlds,
            palette,
            sockets,
            &mut device,
            &mut commands,
        )
        .unwrap();
        assert_eq!(v.status, 0);
        assert_eq!(v.completed, frames as u64);
        assert_eq!(v.detail, palette_work::run(stage, frames));
        if stage == 2 {
            assert_eq!(&commands[..4], &[0, 0, 0, 196608]);
            for i in 0..64 {
                let off = i * 64;
                assert_eq!(
                    &commands[4 + 4 * i..8 + 4 * i],
                    &[1, off as u32, 196608 + off as u32, 64]
                );
                assert_eq!(
                    &device[196608 + off + 48..196608 + off + 52],
                    &1f32.to_le_bytes()
                );
                assert_eq!(&device[196608 + off + 52..196608 + off + 64], &[0; 12]);
            }
            let mut expected = Vec::new();
            for m in palette.iter().chain(sockets[..12].iter()) {
                expected.extend(m.to_le_bytes());
            }
            assert_eq!(&device[..expected.len()], &expected);
        }
    }
}
