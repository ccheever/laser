// Both the stock oracle and the integrated probe use the original named
// decoder. Only the latter has an opt-in hook for the K constructor.
include!(concat!(env!("GC_PAYLOAD_DIR"), "/payloadread_game.rs"));

fn custom() {
    let mut state = 0x8cc1_07b2_fa61_e575u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut counts = [0usize; 2];
    for i in 0..1_000_000usize {
        let x = next();
        let mut writer = data::Writer::new();
        let tag = next().to_le_bytes();
        writer.bytes(&tag[..x as usize % 9]);
        let mode = (x >> 12) % 12;
        writer.section(|w| {
            if mode != 1 {
                w.u8(i as u8);
                w.i32(next() as i32);
                if mode == 2 {
                    w.u8(42);
                }
            }
        });
        writer.bytes(&next().to_le_bytes()[..(x >> 16) as usize % 9]);
        if mode == 3 {
            writer.bytes(&[0xed, 0xa0, 0x80]);
        } else {
            writer.str(["", "a\0\r\n", "🚲", "é"][(x >> 21) as usize % 4]);
        }
        let first = (x >> 24) as usize % 8;
        let mut bytes = vec![0xcc; first];
        bytes.extend_from_slice(writer.as_bytes());
        match mode {
            4 => bytes.truncate(first + next() as usize % writer.as_bytes().len()),
            5 => bytes.push(0),
            6 => bytes[first..first + 4].fill(255),
            7 => bytes[first + next() as usize % writer.as_bytes().len()] ^= 255,
            8 => {
                let child = first + 4 + x as usize % 9;
                bytes[child..child + 4].fill(255);
            }
            _ => {}
        }
        let end = bytes.len();
        bytes.push(0xdd);
        let src = &bytes[first..end];
        let want = data::decode::<Custom>(src);
        let mut dst = [0x55; 64];
        let row = payload::gc_registered_custom(&bytes, first as u32, src.len() as u32, &mut dst)
            .unwrap_or_else(|e| panic!("{i} {bytes:?} {e:?}"));
        let got = status(row.code, row.at, row.why).map(|_| {
            Custom(
                row.tag,
                row.integer,
                dst[..row.body as usize].to_vec(),
                String::from_utf8(dst[row.body as usize..(row.body + row.name) as usize].to_vec())
                    .unwrap(),
            )
        });
        assert_eq!(got, want, "custom {i} {first} {bytes:?}");
        if got.is_err() {
            assert_eq!(dst, [0x55; 64], "custom {i} {first} {bytes:?}");
        }
        counts[got.is_ok() as usize] += 1;
    }
    println!("custom {counts:?}");
}
