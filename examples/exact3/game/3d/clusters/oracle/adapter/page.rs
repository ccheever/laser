// Execute room requests, borrowing opaque scene and renderer handles.
// The stock example in the adjacent module supplies the independent
// byte stream and CPU readings for the same real room.
#[path = "../tests/room/mod.rs"]
mod room;
mod stock {
    use super::room;
    include!("original_page.rs");
    pub fn frames() -> Vec<u8> {
        lit3d_frames()
    }
}
use exact_gpu_device::flat::Flat;
use g3_native as k;
fn replay(lamps: u32, moving: u32, loops: u32) -> u32 {
    let mut state = [0; 7];
    let op = k::g3_room_begin(lamps, moving, loops, &mut state).unwrap();
    assert_eq!(op, 1);
    let (sim, v, mut r) = room::prepare(
        room::Args {
            lamps: state[1],
            moving: state[2],
            ..room::Args::default()
        },
        room::solids(),
    );
    let mut op = k::g3_room_complete(op, 0, &mut state).unwrap();
    loop {
        match op {
            2 | 3 => {
                let frame = room::draw(&sim, &v, &mut r, f32::from_bits(state[5]), op == 2);
                op = k::g3_room_complete(
                    op,
                    std::hint::black_box(frame).bytes.len() as u32,
                    &mut state,
                )
                .unwrap();
            }
            4 => return state[6],
            _ => unreachable!(),
        }
    }
}
fn main() {
    let expected = stock::frames();
    let frames = room::frames();
    let mut stream = vec![0; 4];
    let mut state = [0; 3];
    let mut op = k::g3_room_stream(
        0,
        frames.len().try_into().unwrap(),
        &mut state,
        &mut [],
        &mut stream,
    )
    .unwrap();
    while op == 1 {
        let [index, _, prior] = state;
        let mut w = vec![0; 128];
        w[1] = frames[index as usize].pack(&mut w);
        w[0] = w.len().try_into().unwrap();
        let cap = k::g3_room_capacity(prior, w[0]).unwrap();
        assert_ne!(cap, 0);
        stream.resize(cap as usize, 0);
        op = k::g3_room_stream(op, index, &mut state, &mut w, &mut stream).unwrap();
    }
    assert_eq!(op, 2);
    let [count, _, len] = state;
    stream.truncate(len as usize);
    assert!(
        stream == expected,
        "frame stream mismatch {} vs {}",
        stream.len(),
        expected.len()
    );
    let mut rows = vec![];
    for (lights, moving, loops) in [
        (0, 0, 0),
        (16, 0, 2),
        (4, 4, 1),
        (128, 8, 103),
        (256, 8, 201),
    ] {
        let got = replay(lights, moving, loops);
        let want = stock::cluster_cpu(lights, moving, loops);
        assert_eq!(got, want);
        rows.push(got);
    }
    let data = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut frames = &data[..];
    let mut replayed = 0;
    while !frames.is_empty() {
        let n = u32::from_le_bytes(frames[..4].try_into().unwrap()) as usize;
        let (record, rest) = frames.split_at(n + 4);
        let f = exact_gpu_device::decode(&record[4..]).unwrap();
        let mut w = vec![0; 128];
        w[1] = f.pack(&mut w);
        w[0] = w.len().try_into().unwrap();
        let mut dst = vec![0; k::g3_room_capacity(0, w[0]).unwrap() as usize];
        let size = k::g3_room_frame(0, &mut w, &mut dst).unwrap() as usize;
        assert_eq!(size, n + 8);
        assert!(dst[4..size] == *record, "encoded record {replayed}");
        replayed += 1;
        frames = rest;
    }
    println!("{count} {len} {} {replayed}", rows.len());
}
