use crate::{xtc, Refusal, Result};
use std::io::{ErrorKind, Read};

pub(crate) fn reason(tag: u64, limit: u64, label: &str) -> String {
    let mut v = vec![0; label.len() + 160];
    let n = xtc::xtc_http_reason(tag, limit, label.as_bytes(), &mut v).unwrap();
    assert!(n > 0 && n <= v.len() as u64);
    v.truncate(n as usize);
    String::from_utf8(v).unwrap()
}
pub(crate) fn name(kind: u32, value: &str) -> Result<String> {
    let mut dst = vec![0; value.len() + 16];
    let n = xtc::xtc_transport_name(kind, value.as_bytes(), &mut dst).unwrap();
    if n == 0 {
        let (code, tag) = match kind {
            1 => ("toolchain.commit-invalid", 13),
            4 => ("toolchain.trust-invalid", 14),
            6 => ("toolchain.hash-mismatch", 15),
            _ => panic!("unknown object kind"),
        };
        return Err(Refusal::new(code, reason(tag, 0, "")));
    }
    dst.truncate(n as usize);
    Ok(String::from_utf8(dst).unwrap())
}
pub(crate) fn url(base: &str, object: &str) -> String {
    let mut v = vec![0; base.len() + object.len() + 1];
    let n = xtc::xtc_transport_url(base.as_bytes(), object.as_bytes(), &mut v).unwrap();
    v.truncate(n as usize);
    String::from_utf8(v).unwrap()
}
pub(crate) fn origin(base: &str, allow: bool) -> Result<()> {
    if xtc::xtc_http_validate_origin_url(base.as_bytes(), allow).unwrap() {
        Ok(())
    } else {
        Err(Refusal::new("toolchain.origin-invalid", reason(11, 0, "")))
    }
}
pub(crate) fn timeout(value: Option<&std::ffi::OsStr>) -> Result<u64> {
    use std::os::unix::ffi::OsStrExt;
    let ms =
        xtc::xtc_transport_timeout(value.is_some(), value.unwrap_or_default().as_bytes()).unwrap();
    if ms == 0 {
        Err(Refusal::new(
            "toolchain.origin-timeout-config",
            reason(12, 0, ""),
        ))
    } else {
        Ok(ms)
    }
}
pub(crate) fn message(head: &crate::ReleaseHead) -> String {
    let mut dst = vec![
        0;
        head.target.len()
            + head.commit.len()
            + head.record_sha256.len()
            + head.core_sha256.len()
            + 80
    ];
    let n = xtc::xtc_release_signed_message(
        head.sequence,
        head.signed_at,
        head.target.as_bytes(),
        head.commit.as_bytes(),
        head.record_sha256.as_bytes(),
        head.core_sha256.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert!(n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub(crate) fn response<R: Read>(
    status: u16,
    headers: &[Vec<u8>],
    mut body: R,
    label: &str,
    limit: u64,
    unavailable: &'static str,
    bounds: &'static str,
    map: impl Fn(&std::io::Error) -> Option<Refusal>,
) -> Result<Option<Vec<u8>>> {
    let mut j = [0; 8];
    let mut r = [0; 3];
    let mut step = 0;
    let mut values = headers.iter();
    let mut out = Vec::new();
    let mut field = &[][..];
    let mut failure = None;
    loop {
        let op = xtc::xtc_http_step(step, status as u32, limit, field, &mut j, &r).unwrap();
        if op == 0 {
            break;
        }
        r = [j[1], 0, 0];
        step = 1;
        match op {
            1 => match values.next() {
                Some(v) => field = v,
                None => r[1] = 1,
            },
            2 => {
                let p = usize::try_from(j[5]).unwrap();
                out.resize(p + j[6] as usize, 0);
                match body.read(&mut out[p..]) {
                    Ok(n) => r[2] = n as u64,
                    Err(e) => {
                        failure = map(&e);
                        r[1] = if failure.is_some() {
                            5
                        } else {
                            match e.kind() {
                                ErrorKind::Interrupted => 1,
                                ErrorKind::TimedOut | ErrorKind::WouldBlock => 2,
                                ErrorKind::InvalidData => 3,
                                _ => 4,
                            }
                        };
                    }
                }
            }
            _ => panic!("unexpected HTTP request {op}"),
        }
    }
    let code = match j[2] {
        0 => {
            out.truncate(j[5] as usize);
            return Ok(Some(out));
        }
        1 => return Ok(None),
        2 => "toolchain.origin-redirect",
        3 => unavailable,
        4 | 5 | 7 => "toolchain.origin-truncated",
        6 => bounds,
        8 => "toolchain.origin-timeout",
        9 => "toolchain.origin-tls",
        10 => return Err(failure.unwrap()),
        _ => panic!("invalid HTTP result"),
    };
    Err(Refusal::new(code, reason(j[2], limit, label)))
}
