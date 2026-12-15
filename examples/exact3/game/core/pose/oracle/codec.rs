// Link the unmodified crate beside the native K library. Use exactly the
// adapter's reader progress / DecodeError mapping for the K result.
include!(env!("POSE_ABI"));
use exact_game_core::{
    data::{self as d, Data},
    math::Pose,
    Transform, WorldPose,
};
include!("adapter/consume.rs");

fn bits(p: Pose) -> [u32; 10] {
    let (t, r, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, r.x, r.y, r.z, r.w, s.x, s.y, s.z].map(f32::to_bits)
}

fn check(src: &[u8], offset: usize) -> bool {
    let bytes = &src[offset..];
    let reader = || {
        let mut r = d::Reader::new(src);
        r.take(offset).unwrap();
        r
    };
    macro_rules! wrapper {
        ($t:ident, $decode:ident, $encode:ident) => {{
            let mut reference = reader();
            let want = $t::decode(&mut reference);
            let mut got = reader();
            let mut words = [0xdeadbeef; 10];
            let n = $decode(bytes, &mut words).unwrap();
            let result = consume(&mut got, n).map(|_| words);
            assert_eq!(got.position(), reference.position());
            assert_eq!(
                result,
                want.as_ref().map(|p| bits(p.0)).map_err(Clone::clone)
            );
            if let Ok(value) = want {
                let mut dst = [0xa5; 41];
                assert_eq!($encode(&words, &mut dst).unwrap(), 40);
                assert_eq!(&dst[..40], d::encode(&value));
                assert_eq!(dst[40], 0xa5);
            } else {
                assert_eq!(words, [0xdeadbeef; 10]);
            }
            let mut reference = reader();
            let mut got = reader();
            let n = gc_data_skip_pose(u32::try_from(bytes.len()).unwrap()).unwrap();
            assert_eq!(consume(&mut got, n), $t::skip(&mut reference));
            assert_eq!(got.position(), reference.position());
        }};
    }
    wrapper!(
        Transform,
        gc_data_decode_transform,
        gc_data_encode_transform
    );
    wrapper!(
        WorldPose,
        gc_data_decode_world_pose,
        gc_data_encode_world_pose
    );
    bytes.len() >= 40
}

fn main() {
    const SEED: u32 = 0xb83a_f149;
    let mut state = SEED;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let edge: [u32; 16] = [
        0, 0x80000000, 1, 0x80000001, 0x007fffff, 0x00800000, 0x3f800000, 0x7f7fffff, 0xff7fffff,
        0x7f800000, 0xff800000, 0x7fc00000, 0xffc01234, 0x7f812345, 0xff800001, 0xffffffff,
    ];
    let (mut accepted, mut refused) = (0, 0);
    for i in 0..1_310_720 {
        let mut buf = [0u8; 72];
        for chunk in buf.chunks_exact_mut(4) {
            chunk.copy_from_slice(&random().to_le_bytes());
        }
        let offset = i % 8;
        let len = if i % 5 == 0 {
            (i / 40) % 40
        } else {
            40 + (i / 40) % 25
        };
        let field = offset + 4 * (i / 8 % 10);
        buf[field..field + 4].copy_from_slice(&edge[i / 80 % edge.len()].to_le_bytes());
        let src = &buf[..offset + len];
        match std::panic::catch_unwind(|| check(src, offset)) {
            Ok(true) => accepted += 1,
            Ok(false) => refused += 1,
            Err(error) => {
                eprintln!("seed={SEED:#x} case={i} offset={offset} bytes={src:02x?}");
                std::panic::resume_unwind(error);
            }
        }
    }
    println!("{{\"seed\":{SEED},\"inputs_per_wrapper\":{},\"encoded_per_wrapper\":{accepted},\"refused_per_wrapper\":{refused},\"skips\":{}}}",
             accepted+refused, 2*(accepted+refused));
}
