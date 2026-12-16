// Keep the raw bytes live while the decoder borrows subranges. Host
// handles are private to read_records and never appear in K storage.
fn malformed(
    request: &Request,
    path: &str,
    tag: u32,
    arg: u32,
    detail: &str,
    point: &[u32],
) -> Box<Diagnostic> {
    let mut dst = vec![0; 512 + 2 * path.len() + detail.len()];
    let n = k::xcli_fix_malformed(path.as_bytes(), detail.as_bytes(), tag, arg, &mut dst).unwrap();
    let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
    let policy = r.num();
    let mut d = Diagnostic::new(ids::FIX_RECORDS_MALFORMED, r.text())
        .lost(r.text())
        .expected(r.text());
    let title = r.text();
    let argv = (0..r.num()).map(|_| r.text()).collect::<Vec<_>>();
    d = d.fix(Fix::command(title, Applicability::None, argv));
    let actual = r.text();
    assert!(r.0.is_empty());
    Box::new(match policy {
        0 => d.actual(actual),
        1 => {
            let (line, at) = super::target_at(request);
            d.range(line.token(at)).actual(actual)
        }
        2 => d.range(Range {
            file: path.to_owned(),
            start: point[5] as usize,
            end: point[5] as usize,
            line: point[6] as usize,
            column: point[7] as usize,
        }),
        _ => unreachable!(),
    })
}

fn parse_records(request: &Request, path: &str, bytes: &[u8]) -> Result<Records, Box<Diagnostic>> {
    let mut result = [0; 8];
    let mut scratch = vec![0; 256];
    loop {
        match k::xcli_fix_records(bytes, &mut scratch, &mut result).unwrap() {
            -1 => scratch.resize(scratch.len() * 2, 0),
            0 => break,
            other => unreachable!("record selector {other}"),
        }
    }
    if result[0] != 0 {
        return Err(malformed(request, path, result[0], 0, "", &result));
    }
    let fields = k::xcli_fix_selection(bytes.len().try_into().unwrap(), &result).unwrap();
    assert_ne!(fields.end, 0);
    let producer = match fields.stop {
        0 => None,
        stop => Some(decode::arguments(
            &bytes[fields.argv as usize..stop as usize],
        )),
    };
    let selected = &bytes[fields.first as usize..fields.end as usize];
    if let Some(records) = decode::records(selected) {
        return Ok(Records {
            records,
            producer,
            selected: selected.to_vec(),
        });
    }
    // The compatibility path runs only for an already valid JSON array.
    // Keep the source immutable until K has selected the first failure or
    // published the full normalized input to the diagnostic reader.
    let mut buf = vec![0; selected.len()];
    let mut names = vec![0; selected.len()];
    let mut tape = vec![0; 4 * selected.len() + 4];
    let mut stack = [0; 640];
    let mut output = vec![0; 256 + selected.len()];
    let n = loop {
        let n = k::xcli_fix_normalize(
            selected,
            &mut buf,
            &mut tape,
            &mut names,
            &mut stack,
            &mut output,
        )
        .unwrap();
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        output.resize(output.len().checked_mul(2).unwrap(), 0);
    };
    let mut packet = Reader(&output[..n]);
    let index = packet.num() as u32;
    if index != u32::MAX {
        let message = std::str::from_utf8(packet.0).unwrap();
        return Err(malformed(request, path, 3, index, message, &[]));
    }
    let selected = packet.0.to_vec();
    let records = decode::records(&selected).expect("normalized diagnostic array");
    Ok(Records {
        records,
        producer,
        selected,
    })
}

fn read_records(request: &Request, path: &str) -> Result<Records, Box<Diagnostic>> {
    let mut state = [0; 5];
    let mut reader: Option<Box<dyn Read>> = None;
    let mut buf = Vec::new();
    let mut detail = String::new();
    let (mut reply, mut count) = (0, 0);
    loop {
        let op = k::xcli_fix_read(path.as_bytes(), reply, count, &mut state).unwrap();
        reply = 0;
        count = 0;
        let result = match op {
            0 => {
                if state[3] != 0 {
                    return Err(malformed(request, path, 4, state[3], &detail, &[]));
                }
                return parse_records(request, path, &buf[..state[1] as usize]);
            }
            1 => {
                let cwd = request.cwd.as_os_str().as_bytes();
                let mut joined = vec![0; cwd.len() + path.len() + 1];
                let mut name = vec![0; joined.len()];
                let len =
                    k::xcli_fix_identity(cwd, path.as_bytes(), &[], 0, &mut joined, &mut name)
                        .unwrap();
                let target = std::ffi::OsStr::from_bytes(&name[..usize::try_from(len).unwrap()]);
                std::fs::File::open(target).map(|f| reader = Some(Box::new(f)))
            }
            2 => {
                reader = Some(Box::new(std::io::stdin()));
                Ok(())
            }
            3 => {
                let start = state[1] as usize;
                buf.resize(start + state[2] as usize, 0);
                reader
                    .as_mut()
                    .unwrap()
                    .read(&mut buf[start..])
                    .map(|n| count = u32::try_from(n).unwrap())
            }
            4 => {
                drop(reader.take());
                Ok(())
            }
            _ => unreachable!("unexpected reader operation {op}"),
        };
        if let Err(error) = result {
            detail = error.kind().to_string();
            reply = match error.kind() {
                std::io::ErrorKind::NotFound => 1,
                std::io::ErrorKind::Interrupted => 3,
                _ => 2,
            }
        }
    }
}
