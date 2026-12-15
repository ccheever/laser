use super::{k, r};
use r::{DecodeError::*, Reader, Writer};
#[test]
fn fields() {
    let mut seed = 0x85676696d7fb7e2du64;
    let mut w = Writer::new();
    for i in 0..100000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let x = [
            0,
            1,
            1 << 63,
            1 << 31,
            0x7fc00001,
            0xff800001,
            0x7ff0000000000000,
            0x7ff0000000000001,
            u64::MAX,
        ]
        .get(i)
        .copied()
        .unwrap_or(seed);
        let mut b = [0xa5; 13];
        w.clear();
        w.f32(f32::from_bits(x as u32));
        w.f64(f64::from_bits(x));
        assert_eq!(k::gd_put(&mut b, 0, 9, x), Ok(4));
        assert_eq!(k::gd_put(&mut b, 4, 10, x), Ok(12));
        assert_eq!(w.as_bytes(), &b[..12]);
        assert_eq!(b[12], 0xa5);
        let kind = 1 + i as u32 % 8;
        let n = 1 << ((kind - 1) % 4);
        let mut buf = [55; 10];
        assert_eq!(k::gd_put(&mut buf, 1, kind, x), Ok(1 + n));
        assert_eq!(&buf[1..1 + n as usize], &x.to_le_bytes()[..n as usize]);
        let a = k::gd_inspect(&buf, kind, 1).unwrap();
        assert_eq!(
            (a.pos, a.code, a.ty),
            (1 + n, 0, x << (64 - 8 * n) >> (64 - 8 * n))
        );
        let short = k::gd_inspect(&buf[..n as usize], kind, 1).unwrap();
        assert_eq!((short.code, short.pos, short.at), (1, 1, n));
        let bytes = x.to_le_bytes();
        let s = &bytes[..i % 9];
        assert_eq!(k::gd_utf8(s).unwrap(), std::str::from_utf8(s).is_ok());
        let mut wire = Vec::from((s.len() as u32).to_le_bytes());
        wire.extend(s);
        let got = k::gd_inspect(&wire, 11, 0).unwrap();
        let mut reader = Reader::new(&wire);
        let want = reader.str();
        assert_eq!(got.pos as usize, reader.position());
        match want {
            Ok(text) => assert_eq!((got.code, got.tag), (0, text.len() as u32)),
            Err(Invalid {
                at: 0,
                what: "UTF-8",
            }) => assert_eq!((got.code, got.at, got.why), (2, 0, 4)),
            _ => unreachable!(),
        }
    }
    for b in 0..=255u8 {
        let v = k::gd_inspect(&[b], 0, 0).unwrap();
        assert_eq!(v.code == 0, Reader::new(&[b]).bool().is_ok());
        assert_eq!(v.pos, 1);
    }
}
#[test]
fn lists() {
    for n in [0, 1, 3, 8, 255, u32::MAX] {
        for m in [0, 1, 2, 3, 4, 5, 255] {
            let mut input = n.to_le_bytes().to_vec();
            input.extend(0..m as u8);
            for i in 0..=input.len() {
                let src = &input[..i];
                let mut buf = [77; 256];
                let got = k::gd_list(&mut buf, src, false).unwrap();
                match r::decode::<Vec<u8>>(src) {
                    Ok(b) => {
                        assert_eq!(got.code, 0);
                        assert_eq!(&buf[..got.tag as usize], b);
                    }
                    Err(End { at }) => assert_eq!((got.code, got.at), (1, at as u32)),
                    Err(Invalid { at, what }) => assert_eq!(
                        (got.code, got.at, got.why),
                        (
                            2,
                            at as u32,
                            if what == "a count within the bytes" {
                                3
                            } else {
                                assert_eq!(what, "the end of the value");
                                5
                            }
                        )
                    ),
                    _ => unreachable!(),
                }
            }
        }
    }
}
