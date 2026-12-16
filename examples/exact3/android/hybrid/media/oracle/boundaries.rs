#[test]
fn ah_wire_boundaries() {
    use crate::{symbols::*, transforms::*, vectors::*, video::*};
    for name in [
        "",
        "heart",
        "arrow-left",
        "sf/heart.fill",
        "plus",
        "no-such-icon",
        "icon||0 0 1 1|M0 0|",
        "icon||0 0 24 24|evenodd:M1 2L3.125 -0.0034; M0 1C2 3 4 5 6 7Z|",
        "icon||0 0 0 1|M0 0|",
        "icon||0 0 1 1|M1 1,|",
        "icon||0 0 1 1|M1e19 -1e20|",
        "icon||0 0 2 3|; ;|",
        "icon||0 0 2 3|M2 3; M2|",
        "icon||0 0 1 1|M0 0h1v2z|",
        "icon||0 0 1 1|M-0.0005 0.0005 L0.0015 -0.0015|",
        "icon||0 0 1 1|M2147483648 -2147483648|",
        "icon||0 0 1 1|M1e38 -1e38|",
        "icon||0 0 1 1|M1 2; M1 2a1 1 0 1 0 3 2|",
        "icon||0 0 1 1|M0 0 L1 2; C7 6 5 4 3 2; Z|",
        "icon||0 0 -1 1|M1 2|",
        "icon||0 0 1 -1|M1 2|",
    ] {
        let _ = encode_symbol(name);
    }
    for magic in [VIDEO_TAIL_MAGIC, VECTOR_TAIL_MAGIC, TRANSFORM_TAIL_MAGIC] {
        let mut b = magic.to_le_bytes().to_vec();
        b.push(3);
        for x in [2u32, 17, 5, 1, 7] {
            b.extend(x.to_le_bytes());
        }
        if magic == TRANSFORM_TAIL_MAGIC {
            for x in [2f32, -0., 3.5, 4., 5., -7.] {
                b.extend(x.to_le_bytes());
            }
        } else {
            b.extend(6u32.to_le_bytes());
            b.push(12);
            if magic == VECTOR_TAIL_MAGIC {
                b.extend(1234u32.to_le_bytes());
                b.extend(1u32.to_le_bytes());
                b.extend(2u32.to_le_bytes());
                b.push(7);
                for v in [9u32, 42, 99] {
                    b.extend(v.to_le_bytes());
                }
            } else {
                b.extend(4u32.to_le_bytes());
                b.extend("🚲".as_bytes());
            }
        }
        let read = |s: &[u8]| match magic {
            VIDEO_TAIL_MAGIC => decode_video_tail(s).is_some(),
            VECTOR_TAIL_MAGIC => decode_vector_tail(s).is_some(),
            _ => decode_transform_tail(s).is_some(),
        };
        assert!(read(&b));
        for n in 0..b.len() {
            assert!(!read(&b[..n]));
        }
        let mut c = b.clone();
        c.push(1);
        assert_eq!(read(&c), magic != VIDEO_TAIL_MAGIC);
        for i in [0, 4, 5, 17, b.len() - 1] {
            let mut c = b.clone();
            c[i] = 255;
            let _ = read(&c);
        }
        if magic == TRANSFORM_TAIL_MAGIC {
            b[25..29].copy_from_slice(&f32::INFINITY.to_le_bytes());
            assert!(!read(&b));
        }
    }
}
