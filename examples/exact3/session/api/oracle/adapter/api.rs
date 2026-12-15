#[allow(unsafe_code)]
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}

impl Refused {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        let message = message.into();
        let mut bytes = vec![0; message.len()];
        assert_eq!(
            k::sa_refused(code as u32, message.as_bytes(), &mut bytes).unwrap(),
            code as u32
        );
        Self {
            code,
            message: String::from_utf8(bytes).unwrap(),
        }
    }
}
pub fn checkpoint(turns: u64, digest: u64) -> String {
    let mut dst = vec![0; 37];
    let len = k::sa_checkpoint(turns, digest, &mut dst).unwrap();
    assert!(len > 0);
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
pub fn parse_checkpoint(id: &str) -> Option<(u64, u64)> {
    let mut pair = [0; 2];
    k::sa_parse(id.as_bytes(), &mut pair)
        .unwrap()
        .then_some((pair[0], pair[1]))
}
pub fn send<T: Serialize>(to: &mut impl io::Write, record: &T) -> io::Result<()> {
    let payload = wire::<T>(&serde_json::to_vec(record)?)?;
    let mut line = vec![0; payload.len() + 1];
    let n = k::sa_send(&payload, &mut line).unwrap();
    if n < 0 {
        return Err(io::Error::other("invalid session record"));
    }
    to.write_all(&line[..n as usize])?;
    to.flush()
}
pub fn receive<T: DeserializeOwned>(from: &mut impl BufRead) -> io::Result<Option<T>> {
    let mut line = Vec::new();
    loop {
        let buf = match from.fill_buf() {
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            buf => buf?,
        };
        let n = k::sa_next(line.len() as u64, buf).unwrap();
        if n < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Host reply exceeds 16 MiB.",
            ));
        }
        line.extend_from_slice(&buf[..n as usize]);
        from.consume(n as usize);
        if n == 0 || line.last() == Some(&10) {
            break;
        }
    }
    match k::sa_receive(&line).unwrap() {
        0 => Ok(None),
        -2 => Err(serde_json::from_slice::<T>(&line)
            .err()
            .map(io::Error::from)
            .unwrap_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid JSON"))),
        _ => Ok(Some(serde_json::from_slice(&wire::<T>(&line)?)?)),
    }
}

// Convert the foreign Serde representation to the local record schema.
// Types outside this crate have no session-specific policy.
fn wire<T>(src: &[u8]) -> io::Result<Vec<u8>> {
    let name = std::any::type_name::<T>();
    let kind = if name.starts_with("exact_session_api::") {
        match name.rsplit("::").next().unwrap() {
            "Request" => 10,
            "Op" => 11,
            "Until" => 31,
            "Code" => 33,
            "Range" => 34,
            "Reply" => 35,
            "Answer" => 37,
            "Refused" => 38,
            "DeliveryReport" => 39,
            "WorkHandle" => 40,
            "OpenVerdict" => 41,
            "Ended" => 49,
            "EditRefused" => 50,
            "EditedStyle" => 51,
            "EditPlace" => 52,
            "Called" => 53,
            "Recorded" => 54,
            "Input" => 55,
            "Handler" => 56,
            "Commit" => 57,
            "Revisions" => 58,
            "Written" => 59,
            "Issued" => 69,
            "Cited" => 70,
            "Settled" => 71,
            "How" => 72,
            "Requested" => 73,
            "Why" => 74,
            "ProvenanceExpired" => 75,
            "Stated" => 76,
            "Noded" => 77,
            "Absent" => 78,
            "Excluded" => 79,
            _ => 0,
        }
    } else {
        0
    };
    let mut dst = vec![0; src.len() + 32];
    let (mut tape, mut nodes, mut text) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        let n = k::sa_encode(kind, src, &mut tape, &mut nodes, &mut text, &mut dst)
            .map_err(|_| io::Error::other("session wire trap"))?;
        if n == -3 {
            let size = nodes
                .len()
                .max(128usize)
                .checked_mul(2)
                .ok_or_else(|| io::Error::other("session scratch capacity"))?;
            tape.resize(size, 0);
            nodes.resize(size, 0);
            text.resize(size, 0);
            continue;
        }
        if n == -1 {
            dst.resize(
                dst.len()
                    .checked_mul(2)
                    .ok_or_else(|| io::Error::other("session wire capacity"))?,
                0,
            );
            continue;
        }
        if n < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid session record",
            ));
        }
        dst.truncate(n as usize);
        return Ok(dst);
    }
}
