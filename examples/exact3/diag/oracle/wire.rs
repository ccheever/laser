fn part(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    out.extend(bytes)
}
fn plan_wire(result: &Result<Vec<PlannedFile>, Vec<EditError>>) -> Vec<u8> {
    let mut out = vec![];
    match result {
        Ok(plans) => {
            for p in plans {
                out.push(b'P');
                for v in [
                    p.file.as_bytes(),
                    p.before.as_bytes(),
                    p.after.as_bytes(),
                    &p.bytes,
                ] {
                    part(&mut out, v)
                }
            }
        }
        Err(errors) => {
            for e in errors {
                let (kind, file, detail) = match e {
                    EditError::Unreadable { file, error } => (b'U', file, vec![error.clone()]),
                    EditError::Stale {
                        file,
                        expected,
                        actual,
                    } => (b'S', file, vec![expected.clone(), actual.clone()]),
                    EditError::OutOfRange {
                        file,
                        start,
                        end,
                        len,
                    } => (
                        b'R',
                        file,
                        vec![start.to_string(), end.to_string(), len.to_string()],
                    ),
                    EditError::Overlap {
                        file,
                        first,
                        second,
                    } => (
                        b'O',
                        file,
                        [first.0, first.1, second.0, second.1]
                            .map(|v| v.to_string())
                            .to_vec(),
                    ),
                };
                out.push(kind);
                part(&mut out, file.as_bytes());
                for v in detail {
                    part(&mut out, v.as_bytes())
                }
            }
        }
    }
    out
}
