// Appended to a second copy of the fixture module. Original tests and
// implementations are unchanged. Record once per distinct writer input.
fn capture(bytes: &[u8], wide: bool) {
    use std::io::Write;
    let mut full = ReplyWriter::new(usize::MAX);
    let encode = |writer: &mut ReplyWriter| {
        if wide {
            writer.write_utf16(bytes)
        } else {
            writer.write_latin1(bytes)
        }
    };
    full.push(3).unwrap();
    encode(&mut full).unwrap();
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("IBX_CASES").unwrap())
        .unwrap();
    for n in [wide as usize, bytes.len(), full.out.len()] {
        file.write_all(&(u32::try_from(n).unwrap()).to_le_bytes()).unwrap();
    }
    file.write_all(bytes).unwrap();
    file.write_all(&full.out).unwrap();
    for limit in [full.out.len() - 1, full.out.len(), 3 * full.out.len()] {
        let mut w = ReplyWriter::new(limit);
        // Isolate the requested size from initial capacity and doubling.
        w.out = Vec::with_capacity(1);
        w.push(3).unwrap();
        let end = match encode(&mut w) {
            Ok(()) => {
                assert_eq!(w.out, full.out);
                u32::try_from(w.out.len()).unwrap()
            }
            Err(ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded { limit_bytes })) => {
                assert_eq!(limit, limit_bytes);
                assert_eq!(w.out, [3]);
                0
            }
            _ => panic!("unexpected writer error"),
        };
        file.write_all(&end.to_le_bytes()).unwrap();
        let reserved = u32::try_from(w.out.capacity()).unwrap() - 1;
        file.write_all(&reserved.to_le_bytes()).unwrap();
    }
}

#[test]
fn boundaries() {
    let mut seed = 0x8155271u32;
    for n in 0..32 {
        let mut input = vec![0; n];
        for b in &mut input {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            *b = seed as u8;
        }
        capture(&input, true);
        capture(&input, false);
    }
}
