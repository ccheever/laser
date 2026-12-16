fn transfer_vectors() {
    use super::{case, example, RunFile};
    for i in 0..96usize {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let files = native.store.files.get_mut();
        p.seal = [16384, 32768, 65536, 131072][i % 4];
        for (stream, number) in [(2, 9), (VALUES, 10)] {
            p.files.insert(
                number,
                RunFile {
                    number,
                    values: number == 10,
                    end: UNIT,
                    ..Default::default()
                },
            );
            p.streams[stream].open = Some(number);
        }
        let mut out = p.appends(2, 100);
        out.apart = Some(Box::new(p.appends(VALUES, 100)));
        let stop = p.stop();
        let mut empty = vec![];
        let mut rows = vec![];
        for j in 0..6usize {
            let key = vec![1 + j as u8];
            let length = [1024, 2048, 8192, 127, 7, 3072][(i + j) % 6];
            let file = if (i / 4 + j) % 5 == 0 { 11 } else { 8 };
            let ptr = Pointer {
                file,
                offset: UNIT + (j as u64) * 16384,
                length,
                checksum: 77 + j as u32,
            };
            let (value, pointer) = match (i / 6 + j) % 8 {
                1 => (None, false),
                2 => (Some(vec![9]), false),
                _ => (Some(ptr.encode()), true),
            };
            rows.push((key, value, None, pointer));
        }
        if i % 11 == 0 {
            rows[5].1 = Some(vec![0; 19]);
            rows[5].3 = true;
        }
        let given = rows.clone();
        let result = p.relocate(files, &mut out, rows, 8, &mut empty);
        let copied = empty
            .chunks_exact(2)
            .map(|pair| {
                assert_eq!(pair[0].bytes, -pair[1].bytes);
                assert_eq!(pair[0].key, pair[1].key);
                (pair[0].key[0], pair[0].file, pair[1].file, pair[1].bytes)
            })
            .collect::<Vec<_>>();
        let mut bytes = 0;
        case("mccopy", i);
        println!("\tvar s: FixedArray[u64,4]=fixed_new()\n\tvar p=sw_pointer_new()\n\tvar b: FixedArray[u8,20]=fixed_new()");
        for (key, value, _, pointer) in given {
            let raw = value.unwrap_or_default();
            let bad = pointer && raw.len() != 20;
            let matched = copied.iter().find(|row| row.0 == key[0]);
            let op = if bad { 2 } else { u32::from(matched.is_some()) };
            let encoded = raw
                .iter()
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>();
            println!("\tif sw_transfer_row(edit s: s.as_mut_slice(), edit p:, victim: 8, stop: {stop}, total: {bytes}, pointer: {pointer}, value: b\"{encoded}\")!={op}: return false");
            if bad {
                break;
            }
            if let Some(&(_, from, to, n)) = matched {
                let mut expected = Pointer::decode(&raw).unwrap();
                expected.file = to;
                expected.offset = UNIT + bytes;
                let data = expected
                    .encode()
                    .iter()
                    .map(|b| format!("\\x{b:02x}"))
                    .collect::<String>();
                println!("\tif not sw_transfer_copied(edit s: s.as_mut_slice(), edit p:, file: {to}, offset: {}, drop_row: false, edit value: b.as_mut_slice()): return false",expected.offset);
                println!("\tif s[2]!={from} or s[3]!={to} or p.file!={to} or p.offset!={} or p.length!={n} or p.checksum!={}: return false",expected.offset,expected.checksum);
                println!("\tif sw_run_order(a: b.as_slice(), b: b\"{data}\")!=0: return false");
                bytes += n as u64;
            }
        }
        match result {
            Ok((part,done,moved))=>println!("\treturn sw_transfer_rewrite(s: s.as_slice(), unconfirmed: false)=={} and (s[0]==0)=={done} and s[1]=={moved}",part.is_some()),
            Err(Refusal::CannotRecover(msg)) if msg=="a pointer is not 20 bytes"=>println!("\treturn s[1]=={}",copied.len()),
            Err(e)=>panic!("{e:?}")
        }
    }
}
