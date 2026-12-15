// Drive the original Files on real byte sequences. Preserve all prior
// commands even when one fails, including the position of a torn write.
#[test]
fn fh_core_model() {
    use std::io::Write;
    let mut out = fs::File::create(std::env::var_os("FH_MODEL_TRACE").unwrap()).unwrap();
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for fault in [0u64, 1, 2, 3, 4, 5] {
        let mut history = Vec::new();
        let mut payload = Vec::new();
        let mut record =
            |op: u64, id: u32, at: u64, n: u64, data: &[u8], value: Result<Vec<u8>, Refusal>| {
                let pos = payload.len();
                for v in [op, id as u64, at, n, pos as u64, 0] {
                    history.extend(v.to_le_bytes());
                }
                payload.extend_from_slice(data);
                let mut reply = Vec::new();
                match value {
                    Ok(b) => {
                        reply.push(0);
                        reply.extend_from_slice(&b);
                    }
                    Err(Refusal::NotFound) => reply.push(1),
                    Err(Refusal::ShortRead) => reply.push(2),
                    Err(Refusal::NoSpace) => reply.push(3),
                    Err(Refusal::Host(m)) if m == "file number already used" => reply.push(4),
                    Err(Refusal::Host(_)) => reply.push(5),
                    err => panic!("{err:?}"),
                }
                writeln!(
                    out,
                    "model {} :{} {}",
                    hex(&history),
                    hex(&payload),
                    hex(&reply)
                )
                .unwrap();
            };
        let b = b"hello";
        let mut files = Files::from_image([(7, Rc::new(b.to_vec()))].into_iter().collect());
        record(9, 7, 0, 5, b, Ok(vec![]));
        record(6, 3, 0, 0, &[], files.create(3).map(|_| vec![]));
        record(6, 3, 0, 0, &[], files.create(3).map(|_| vec![]));
        if fault != 0 {
            let (status, error) = match fault {
                1 => (2, Refusal::ShortRead),
                2 | 4 | 5 => (3, Refusal::NoSpace),
                _ => (5, Refusal::Host("seed".into())),
            };
            files.fail_at(fault as usize, error);
            record(8, 0, fault, status, &[], Ok(vec![]));
        }
        let read = |f: &mut Files, id, at, n| {
            let mut b = vec![0; n];
            f.read(id, at, &mut b).map(|_| b)
        };
        record(2, 7, 1, 3, &[], read(&mut files, 7, 1, 3));
        record(
            3,
            3,
            510,
            4,
            b"abcd",
            files.write(3, 510, b"abcd").map(|_| vec![]),
        );
        record(5, 3, 0, 0, &[], files.flush(3).map(|_| vec![]));
        record(4, 7, 3, 0, &[], files.truncate(7, 3).map(|_| vec![]));
        record(3, 7, 3, 2, b"zy", files.write(7, 3, b"zy").map(|_| vec![]));
        for id in [3, 7] {
            record(
                1,
                id,
                0,
                0,
                &[],
                files.len(id).map(|v| v.to_le_bytes().to_vec()),
            );
        }
        record(2, 3, 509, 3, &[], read(&mut files, 3, 509, 3));
        record(2, 3, 511, 3, &[], read(&mut files, 3, 511, 3));
        record(2, 7, 1, 4, &[], read(&mut files, 7, 1, 4));
        let inventory = |f: &Files| {
            let ids = f.present();
            let mut data = (ids.len() as u32).to_le_bytes().to_vec();
            for id in ids {
                data.extend(id.to_le_bytes())
            }
            Ok(data)
        };
        record(10, 0, 0, 0, &[], inventory(&files));
        record(7, 3, 0, 0, &[], files.remove(3).map(|_| vec![]));
        record(10, 0, 0, 0, &[], inventory(&files));
        record(
            1,
            3,
            0,
            0,
            &[],
            files.len(3).map(|v| v.to_le_bytes().to_vec()),
        );
    }
}
