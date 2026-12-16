#[allow(unsafe_code)]
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}

impl Refused {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        let message = message.into();
        let mut bytes = vec![0; message.len()];
        let result = k::sa_refused(code as u32, message.as_bytes(), &mut bytes).unwrap();
        let code = [
            Code::Closed,
            Code::OutOfOrder,
            Code::Malformed,
            Code::UnknownCheckpoint,
            Code::NotReproduced,
            Code::Missed,
            Code::NoHost,
            Code::Busy,
            Code::EditRefused,
        ][result as usize];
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
        .ok()?
        .then_some((pair[0], pair[1]))
}
pub fn send<T: Serialize>(to: &mut impl io::Write, record: &T) -> io::Result<()> {
    let payload = encode::<T>(&serde_json::to_vec(record)?, true, false)?;
    let limit = || io::Error::other("session output exceeds storage limit");
    let size = u32::try_from(payload.len())
        .ok()
        .and_then(|n| n.checked_add(1))
        .ok_or_else(limit)?;
    let mut line = vec![0; size as usize];
    let n = k::sa_send(&payload, &mut line).unwrap();
    if n < 0 {
        return Err(io::Error::other("invalid session record"));
    }
    let total = u32::try_from(n).map_err(|_| limit())?;
    let mut request = 0u64;
    let mut error = None;
    loop {
        let start = request as u32 as usize;
        let result = match request >> 32 {
            0 => to.write(&line[start..n as usize]),
            1 => to.flush().map(|_| 0),
            2 => return Ok(()),
            3 => return Err(error.unwrap()),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "failed to write whole buffer",
                ));
            }
        };
        let (status, count) = match result {
            Ok(count) => (0, u32::try_from(count).map_err(|_| limit())?),
            Err(e) => {
                let code = if e.kind() == io::ErrorKind::Interrupted {
                    1
                } else {
                    2
                };
                error = Some(e);
                (code, 0)
            }
        };
        request = k::sa_write(total, request, status, count).unwrap();
    }
}
pub fn receive<T: DeserializeOwned>(from: &mut impl BufRead) -> io::Result<Option<T>> {
    let mut line = Vec::new();
    let mut held = 0;
    loop {
        let mut error = None;
        let (status, buf) = match from.fill_buf() {
            Ok(buf) => (0, buf),
            Err(e) => {
                let code = if e.kind() == io::ErrorKind::Interrupted {
                    1
                } else {
                    2
                };
                error = Some(e);
                (code, &[][..])
            }
        };
        // The extra byte lets K distinguish an exact limit from an
        // overlong chunk without narrowing an arbitrary BufRead loan.
        let buf = &buf[..buf.len().min(16 * 1024 * 1024 + 1)];
        let mut action = k::sa_fill(held as u64, status, buf, &mut line[held..]).unwrap();
        if action >> 32 == 5 {
            line.resize(held + action as u32 as usize, 0);
            action = k::sa_fill(held as u64, status, buf, &mut line[held..]).unwrap();
        }
        let count = action as u32 as usize;
        match action >> 32 {
            0 | 1 => {
                held += count;
                from.consume(count);
                if action >> 32 == 1 {
                    break;
                }
            }
            2 => {
                let mut dst = [0; 64];
                let n = k::sa_problem(&mut dst).unwrap();
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
                ));
            }
            3 => continue,
            4 => return Err(error.unwrap()),
            _ => return Err(io::Error::other("session input capacity")),
        }
    }
    let status = k::sa_receive(&line).unwrap();
    match status {
        0 => Ok(None),
        // A typed struct can discard unknown fields deeper than a Value.
        // Try its K schema before delegating foreign visitors and errors.
        -2 | 1 => match wire::<T>(&line) {
            Err(e) if status == -2 && e.kind() == io::ErrorKind::InvalidData => {
                read_original(&line)
            }
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(item) => Ok(Some(item)),
                // Foreign visitors must report positions in the original frame.
                Err(_) => read_original(&line),
            },
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                let _ = serde_json::from_slice::<T>(&line)?;
                Err(e)
            }
            Err(e) => Err(e),
        },
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Host reply exceeds 16 MiB.",
        )),
    }
}

// Only a foreign visitor can give the original error location or accept
// nested ignored fields. The installed check tracks each successful recovery.
fn read_original<T: DeserializeOwned>(line: &[u8]) -> io::Result<Option<T>> {
    let item = serde_json::from_slice(line)?;
    Ok(Some(item))
}

// Convert the foreign Serde representation to the local record schema.
// Types outside this crate have no session-specific policy.
fn wire<T>(src: &[u8]) -> io::Result<Vec<u8>> {
    encode::<T>(src, false, false)
}

fn encode<T>(src: &[u8], outbound: bool, display: bool) -> io::Result<Vec<u8>> {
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
    let kind = if outbound { kind | (1 << 31) } else { kind };
    let capacity = u32::try_from(src.len())
        .ok()
        .and_then(|n| n.checked_add(32))
        .ok_or_else(|| io::Error::other("session wire capacity"))?;
    let mut dst = vec![0; capacity as usize];
    let (mut tape, mut nodes, mut text) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        let call = if display { k::sa_format } else { k::sa_encode };
        let n = call(kind, src, &mut tape, &mut nodes, &mut text, &mut dst)
            .map_err(|_| io::Error::other("session wire trap"))?;
        if n == -3 {
            let size = nodes
                .len()
                .max(256usize)
                .checked_mul(2)
                .filter(|n| u32::try_from(*n).is_ok())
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
                    .filter(|n| u32::try_from(*n).is_ok())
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
