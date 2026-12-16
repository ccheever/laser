fn sw_receive(
    from: &mut impl std::io::BufRead,
    fields: &mut [u32; 15],
    text: &mut Vec<u8>,
    payload: &mut k::SwPayload,
) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::{Error, ErrorKind};
    let mut line = Vec::new();
    loop {
        let filled = from.fill_buf();
        let (chunk, status) = match &filled {
            Ok(data) => (*data, 0),
            Err(e) if e.kind() == ErrorKind::Interrupted => (&[][..], 1),
            Err(_) => (&[][..], 2),
        };
        let step = k::sw_chunk(line.len() as u64, chunk, status).unwrap();
        let n = step as u32 as usize;
        match step >> 32 {
            0 | 1 => {
                line.extend_from_slice(&chunk[..n]);
                from.consume(n);
                if step >> 32 == 1 {
                    break;
                }
            }
            2 => {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Host reply exceeds 16 MiB.",
                ))
            }
            3 => return Ok(None),
            4 => continue,
            5 => return Err(filled.unwrap_err()),
            _ => unreachable!(),
        }
    }
    text.resize(line.len(), 0);
    let valid = k::sw_payload(&line, fields, text, payload).unwrap();
    if !valid {
        // Preserve the host's public parse error on a malformed line.
        sw_other(&line)?;
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Invalid web helper reply",
        ));
    }
    Ok(Some(line))
}

// The host still owns the nested message types and canonical Display.
fn sw_other(line: &[u8]) -> serde_json::Result<serde_json::Value> {
    serde_json::from_slice(line)
}

fn sw_display(line: &[u8]) -> String {
    match sw_other(line) {
        Ok(value) => value.to_string(),
        Err(error) => error.to_string(),
    }
}

fn sw_value(number: k::SwNumber) -> Option<u64> {
    (number.present != 0).then_some(number.value)
}
fn sw_text(text: &[u8], span: k::SwText) -> Option<&str> {
    (span.start != 0).then(|| {
        let start = span.start as usize;
        std::str::from_utf8(&text[start..start + span.size as usize]).unwrap()
    })
}

fn sw_answer(payload: k::SwPayload, line: &[u8]) -> serde_json::Result<Answer> {
    let answer = match payload.answer {
        1 => Answered::Closed,
        2 => Answered::Revisions,
        3 => Answered::Relaunched,
        _ => return serde_json::from_value(sw_other(line)?),
    };
    Ok(Answer {
        at: Revisions {
            applied: payload.applied.value,
            presented: payload.presented.value,
        },
        result: Ok(answer),
    })
}
