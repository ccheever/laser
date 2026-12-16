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
pub(crate) fn response<'a, R: Read>(
    status: u16,
    mut headers: impl Iterator<Item = &'a [u8]>,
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
            1 => match headers.next() {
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

pub(crate) fn parent_read(
    source: u32,
    path: &std::path::Path,
    effect: impl FnOnce(u32, &std::path::Path, u64) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    let raw = path.as_os_str().as_bytes();
    let mut bytes = vec![0; raw.len().max(7)];
    let mut job = [0; 9];
    let op = xtc::xtc_release_read_step(0, source, raw, &[], &mut bytes, 0, false, &mut job, &[]).unwrap();
    let selected = std::ffi::OsStr::from_bytes(&bytes[..job[3] as usize]);
    let result = effect(op, std::path::Path::new(selected), job[4]);
    let reply = [job[1], result.is_err() as u64, 0];
    let done = xtc::xtc_release_read_step(1, source, raw, &[], &mut bytes, 0, false, &mut job, &reply).unwrap();
    assert_eq!(done, 0);
    assert_eq!(job[8] == 1, result.is_ok());
    result
}

pub(crate) fn read_object(
    path: &std::path::Path,
    limit: u64,
    exact: bool,
    kind: &str,
    code: &'static str,
    open: impl FnOnce(bool, &'static str) -> Result<(std::fs::File, std::fs::Metadata)>,
) -> Result<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    let mut request = Some(open);
    let mut handle = None;
    let mut out = vec![];
    let mut j = [0; 9];
    let mut r = [0; 3];
    let mut action = 0;
    let mut failure = None;
    let mut os = String::new();
    let mut invalid = code;
    loop {
        let op = xtc::xtc_release_read_step(
            action,
            0,
            path.as_os_str().as_bytes(),
            kind.as_bytes(),
            &mut [],
            limit,
            exact,
            &mut j,
            &r,
        )
        .unwrap();
        r = [j[1], 0, 0];
        action = 1;
        match op {
            0 => break,
            1 | 2 => {
                invalid = [code, "toolchain.head-invalid"][j[5] as usize];
                match request.take().unwrap()(op == 1, invalid) {
                    Ok((f, m)) => {
                        handle = Some(f);
                        r[2] = m.len()
                    }
                    Err(e) => {
                        failure = Some(e);
                        r[1] = 1;
                    }
                }
            }
            3 => out.clear(),
            4 => {
                let at = usize::try_from(j[4]).unwrap();
                out.resize(at + j[7] as usize, 0);
                match handle.as_mut().unwrap().read(&mut out[at..]) {
                    Ok(n) => r[2] = n as u64,
                    Err(e) => {
                        r[1] = if e.kind() == ErrorKind::Interrupted {
                            2
                        } else {
                            1
                        };
                        os = e.to_string()
                    }
                }
            }
            5 => crate::release::observe("read", kind, j[4] as usize),
            6 => match handle.as_ref().unwrap().metadata() {
                Ok(m) => r[2] = m.len(),
                Err(e) => {
                    r[1] = 1;
                    os = e.to_string()
                }
            },
            7 => drop(handle.take().unwrap()),
            _ => panic!("invalid read request {op}"),
        }
    }
    assert!(handle.is_none());
    let selected = match j[2] {
        0 => {
            assert_eq!(j[8], 1);
            out.truncate(j[4] as usize);
            return Ok(out);
        }
        1 => return Err(failure.unwrap()),
        2 => "toolchain.archive-size",
        3 | 4 => invalid,
        5 => code,
        _ => panic!("unexpected read result"),
    };
    let mut dst = vec![0; kind.len() + os.len() + 96];
    let n = xtc::xtc_release_read_reason(j[2], limit, kind.as_bytes(), os.as_bytes(), &mut dst)
        .unwrap();
    dst.truncate(n as usize);
    Err(Refusal::new(selected, String::from_utf8(dst).unwrap()))
}

pub(crate) fn verify_head(bytes: &[u8], key: &[u8; 32]) -> Result<crate::ReleaseHead> {
    let mut buf = vec![0; bytes.len()];
    let mut msg = vec![0; bytes.len() + 80];
    let mut meta = [0; 12];
    let tag = xtc::xtc_release_verify_head(bytes, key, &mut buf, &mut msg, &mut meta).unwrap();
    let field = |i: usize| {
        let p = meta[i] as usize;
        String::from_utf8(buf[p..p + meta[i + 1] as usize].to_vec()).unwrap()
    };
    match tag {
        0 => Ok(crate::ReleaseHead {sequence:meta[0],signed_at:meta[1],target:field(2),
            commit:field(4),record_sha256:field(6),core_sha256:field(8),signature:field(10)}),
        1 => Err(Refusal::new("toolchain.head-invalid", "repair the origin: its head is not a signed head of the current form; the app's saved receipt stays as it is")),
        2 => Err(Refusal::new("toolchain.head-signature", "repair the origin or use its signing key: the head's signature does not verify; the app's saved receipt stays as it is")),
        3 => Err(Refusal::new("toolchain.head-target", "use an origin whose signed head names a supported toolchain target")),
        _ => panic!("invalid head result {tag}"),
    }
}

pub(crate) struct Record {
    buf: Vec<u8>,
    meta: [u64; 82],
}

impl Record {
    pub(crate) fn field(&self, at: usize) -> &str {
        let start = self.meta[at] as usize;
        let end = start + self.meta[at + 1] as usize;
        std::str::from_utf8(&self.buf[start..end]).unwrap()
    }
    pub(crate) fn tree(&self) -> Option<&str> {
        (self.meta[8] & 1 != 0).then(|| self.field(2))
    }
    pub(crate) fn version(&self) -> Option<&str> {
        (self.meta[8] & 2 != 0).then(|| self.field(4))
    }
    pub(crate) fn part_count(&self) -> usize {
        self.meta[70] as usize
    }
    pub(crate) fn pin(&self, rank: usize) -> (&str, &str, u64) {
        if rank == 0 {
            return ("core", self.field(12), self.meta[14]);
        }
        let at = self.meta[70 + rank] as usize;
        (self.field(at), self.field(at + 2), self.meta[at + 4])
    }
}

pub(crate) fn parse_record(s: &[u8], commit: &str, target: Option<&str>) -> Result<Record> {
    let mut scratch = vec![0; s.len()];
    let mut buf = vec![0; s.len()];
    let mut meta = [0; 82];
    if !xtc::xtc_release_parse_record(
        s,
        commit.as_bytes(),
        target.unwrap_or_default().as_bytes(),
        target.is_some(),
        &mut scratch,
        &mut buf,
        &mut meta,
    )
    .unwrap()
    {
        return Err(Refusal::new(
            "toolchain.record-invalid",
            "repair the pack's commit, target or archive pins",
        ));
    }
    buf.truncate(meta[9] as usize);
    Ok(Record { buf, meta })
}

pub(crate) fn deadline(mode: u32, mut effect: impl FnMut(u32, &mut u64) -> u64) -> u64 {
    let mut job = [0; 25];
    let mut reply = [0; 8];
    let mut action = 0;
    loop {
        let op = xtc::xtc_transport_step(action, &[mode as u8], &mut job, &mut [], &reply).unwrap();
        if op == 0 {
            assert!(job[10] <= 1);
            return job[15];
        }
        assert!(matches!(op, 21 | 24 | 25 | 27));
        let mut generation = job[3];
        let status = effect(job[6] as u32, &mut generation);
        reply = [job[1], 0, status, generation, 0, 0, 0, 0];
        action = 1;
    }
}
pub(crate) fn deadline_failure(tag: u64, object: &str, os: &str) -> Refusal {
    match tag {
        8 => Refusal::new("toolchain.origin-timeout", reason(8, 0, object)),
        16 => Refusal::new(
            "toolchain.io",
            format!("{}{os}); retry", reason(16, 0, object)),
        ),
        17 => Refusal::new("toolchain.io", reason(17, 0, object)),
        _ => panic!("bad deadline result {tag}"),
    }
}
pub(crate) fn clock_left(
    end: Option<std::time::Duration>,
    now: std::time::Duration,
) -> Option<std::time::Duration> {
    let cutoff = end.unwrap_or_default();
    let mut left = [0; 2];
    xtc::xtc_transport_remaining(
        cutoff.as_secs(), cutoff.subsec_nanos(), end.is_none(),
        now.as_secs(), now.subsec_nanos(), &mut left,
    )
    .unwrap()
    .then(|| std::time::Duration::new(left[0], u32::try_from(left[1]).unwrap()))
}
fn clock_sample(end: std::time::Instant) -> Option<std::time::Duration> {
    use std::time::Instant;
    // Instant has no public absolute ticks. Use one local reference for
    // both readings, so no process-wide epoch outlives the operation.
    let epoch = Instant::now();
    clock_left(end.checked_duration_since(epoch), Instant::now().duration_since(epoch))
}
pub(crate) fn remaining(end: std::time::Instant, object: &str) -> Result<std::time::Duration> {
    let mut left = None;
    let tag = deadline(3, |op, _| {
        assert_eq!(op, 1);
        left = clock_sample(end);
        left.is_none() as u64
    });
    if tag != 0 {
        return Err(deadline_failure(tag, object, ""));
    }
    Ok(left.unwrap())
}
pub(crate) fn worker<T: Send + 'static>(
    end: std::time::Instant,
    object: &str,
    read: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    use std::{sync::mpsc, thread};
    let mut call = Some(read);
    let mut receiver = None;
    let mut left = None;
    let mut value = None;
    let mut os = String::new();
    let tag = deadline(0, |op, generation| match op {
        1 => {
            left = clock_sample(end);
            left.is_none() as u64
        }
        2 => {
            let (send, receive) = mpsc::sync_channel(1);
            let do_read = call.take().unwrap();
            let identity = *generation;
            match thread::Builder::new().spawn(move || {
                let _ = send.send((identity, do_read()));
            }) {
                Ok(_) => {
                    receiver = Some(receive);
                    0
                }
                Err(e) => {
                    os = e.to_string();
                    1
                }
            }
        }
        3 => match receiver.take().unwrap().recv_timeout(left.unwrap()) {
            Ok((identity, v)) => {
                *generation = identity;
                value = Some(v);
                0
            }
            Err(mpsc::RecvTimeoutError::Timeout) => 1,
            Err(mpsc::RecvTimeoutError::Disconnected) => 2,
        },
        _ => unreachable!(),
    });
    if tag != 0 {
        return Err(deadline_failure(tag, object, &os));
    }
    value.unwrap()
}
pub(crate) fn download(
    end: std::time::Instant,
    object: &str,
    kind: &str,
    optional: bool,
    get: impl FnOnce(std::time::Duration) -> Result<Option<Vec<u8>>>,
) -> Result<Option<Vec<u8>>> {
    let mut call = Some(get);
    let mut left = None;
    let mut value = None;
    let tag = deadline(if optional { 2 } else { 1 }, |op, _| match op {
        1 => {
            left = clock_sample(end);
            left.is_none() as u64
        }
        4 => {
            let result = call.take().unwrap()(left.unwrap());
            let status = match &result {
                Ok(Some(_)) => 0,
                Ok(None) => 1,
                Err(_) => 2,
            };
            value = Some(result);
            status
        }
        5 => {
            let n = value
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .len();
            crate::release::observe("read", kind, n);
            0
        }
        _ => unreachable!(),
    });
    if tag == 0 || tag == 10 {
        return value.unwrap();
    }
    Err(deadline_failure(tag, object, ""))
}

fn stage_reason(tag: u64, object: &str, error: &str) -> String {
    let mut dst = vec![0; object.len() + error.len() + 128];
    let len = xtc::xtc_release_read_reason(tag, 0, object.as_bytes(), error.as_bytes(), &mut dst)
        .unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
pub(crate) fn staged_file(
    directory: &std::path::Path,
    bytes: &[u8],
    mode: std::fs::Permissions,
) -> Result<tempfile::NamedTempFile> {
    use std::io::Write;
    let mut stage = None;
    let mut permissions = Some(mode);
    let mut job = [0; 8];
    let mut reply = [0; 4];
    let mut action = 0;
    let mut failure = None;
    loop {
        let op =
            xtc::xtc_release_stage(action, false, bytes.len() as u64, &mut job, &reply).unwrap();
        reply = [job[1], 0, 0, job[6]];
        action = 1;
        let result = match op {
            0 => break,
            1 => tempfile::NamedTempFile::new_in(directory).map(|file| stage = Some(file)),
            2 => stage
                .as_mut()
                .unwrap()
                .write(&bytes[job[4] as usize..])
                .map(|n| reply[2] = n as u64),
            3 => stage
                .as_ref()
                .unwrap()
                .as_file()
                .set_permissions(permissions.take().unwrap()),
            4 => stage.as_ref().unwrap().as_file().sync_all(),
            5 => {
                drop(stage.take());
                Ok(())
            }
            _ => panic!("invalid stage request {op}"),
        };
        if let Err(e) = result {
            reply[1] = if e.kind() == ErrorKind::Interrupted {
                2
            } else {
                1
            };
            failure = Some(e);
        }
    }
    match job[2] {
        0 => {
            assert_eq!(job[5], 1);
            Ok(stage.take().unwrap())
        }
        1 => Err(Refusal::new("toolchain.io", failure.unwrap().to_string())),
        7 => Err(Refusal::new("toolchain.io", stage_reason(7, "", ""))),
        _ => unreachable!(),
    }
}
pub(crate) fn sync_after_replace(directory: &std::fs::File, object: &str) -> Result<()> {
    sync_effect(object, || directory.sync_all())
}

pub(crate) fn sync_effect(object: &str, sync: impl FnOnce() -> std::io::Result<()>) -> Result<()> {
    let mut job = [0; 8];
    assert_eq!(
        xtc::xtc_release_stage(0, true, 0, &mut job, &[]).unwrap(),
        6
    );
    let result = sync();
    let reply = [job[1], result.is_err() as u64, 0, 0];
    assert_eq!(
        xtc::xtc_release_stage(1, true, 0, &mut job, &reply).unwrap(),
        0
    );
    match job[2] {
        0 => Ok(()),
        6 => Err(Refusal::new(
            "toolchain.durability-uncertain",
            stage_reason(6, object, &result.unwrap_err().to_string()),
        )),
        _ => unreachable!(),
    }
}

pub(crate) fn archives<'a, F>(
    commit: &str,
    usage: Option<crate::Use>,
    parts: usize,
    pin: impl Fn(usize) -> (&'a str, &'a str, u64),
    mut fetch: impl FnMut(&str, u64) -> Result<Vec<u8>>,
    mut unpack: impl FnMut(&[u8], &str) -> Result<(crate::Manifest, F)>,
    mut accept: impl FnMut(String, Vec<u8>, F) -> Result<()>,
) -> Result<()> {
    let mode = usage.map_or(7, |u| u as u32);
    let n = u32::try_from(parts).unwrap();
    let mut j = [0; 14];
    let mut bytes = None;
    let mut held = None;
    let mut failure = None;
    let mut rows = None;
    let mut op = xtc::xtc_release_archives_step(0, mode, n, &[], &[], &[], &[], &mut j, &[]).unwrap();
    loop {
        let (name, hash, count) = pin(j[3] as usize);
        let mut reply = [j[1], 0, 0, 0];
        let mut expected: &[u8] = &[];
        let mut actual: &[u8] = &[];
        let mut key: &[u8] = &[];
        let mut found: &[u8] = &[];
        let next;
        match op {
            0 => {
                return match j[2] {
                    0 => Ok(()),
                    1 => {
                        let e: Refusal = failure.take().unwrap();
                        Err(Refusal::new(e.code, stage_reason(8, hash, &e.reason)))
                    }
                    2 => Err(Refusal::new(
                        "toolchain.manifest-mismatch",
                        stage_reason(9, name, ""),
                    )),
                    3 => Err(failure.take().unwrap()),
                    _ => unreachable!(),
                }
            }
            1 => expected = name.as_bytes(),
            7 => {
                expected = hash.as_bytes();
                reply[2] = count;
            }
            2 => match fetch(pin(j[10] as usize - 1).1, j[8]) {
                Ok(v) => bytes = Some(v),
                Err(e) => {
                    failure = Some(e);
                    reply[1] = 1;
                }
            },
            3 => match unpack(bytes.as_ref().unwrap(), pin(j[11] as usize - 1).1) {
                Ok((mut manifest, files)) => {
                    rows = Some(std::mem::take(&mut manifest.parts).into_iter());
                    held = Some((manifest, files));
                }
                Err(e) => {
                    failure = Some(e);
                    reply[1] = 1;
                }
            },
            4 => {
                let m = &held.as_ref().unwrap().0;
                reply[1] = m.component as u64;
                reply[2] = rows.as_ref().unwrap().len() as u64;
                expected = commit.as_bytes();
                actual = m.commit.as_bytes();
            }
            5 => {
                let (part, want, size) = pin(j[4] as usize);
                expected = want.as_bytes();
                reply[2] = size;
                key = part.as_bytes();
                next = rows.as_mut().unwrap().next();
                match &next {
                    Some((name, p)) => {
                        found = name.as_bytes();
                        actual = p.sha256.as_bytes();
                        reply[3] = p.archive_bytes;
                    }
                    None => reply[1] = 1,
                }
            }
            6 => {
                assert_eq!((j[11], j[12]), (j[10], j[10]));
                let hash = pin(j[10] as usize - 1).1;
                let (_, files) = held.take().unwrap();
                drop(rows.take());
                if let Err(e) = accept(hash.to_owned(), bytes.take().unwrap(), files) {
                    reply[1] = 1;
                    failure = Some(e);
                }
            }
            _ => panic!("invalid archive request {op}"),
        }
        op = xtc::xtc_release_archives_step(1, mode, n, expected, actual, key, found, &mut j, &reply).unwrap();
    }
}

pub(crate) fn policy(debug: bool, located: bool) -> u32 {
    xtc::xtc_transport_policy(debug, located).unwrap()
}
pub(crate) fn dev_bundle(
    enabled: bool,
    mut read: impl FnMut(&str) -> Option<std::ffi::OsString>,
) -> Option<std::path::PathBuf> {
    let mut probe = 0;
    let mut value = None;
    loop {
        let mut key = [0; 26];
        probe = xtc::xtc_transport_ca(probe, enabled, value.is_some(), &mut key).unwrap();
        value = match probe {
            0 => return None,
            1 | 2 => read(std::str::from_utf8(&key[1..=key[0] as usize]).unwrap()),
            3 => return value.map(std::path::PathBuf::from),
            _ => unreachable!(),
        }
    }
}
pub(crate) fn route(
    kind: u32,
    value: &str,
    remote: bool,
    amount: Option<u64>,
    run: impl FnOnce(u32, &str, &str, u64, &'static str, &'static str, bool) -> Result<Option<Vec<u8>>>,
) -> Result<Option<Vec<u8>>> {
    let object = name(kind, value)?;
    let mut job = [0; 12];
    let mut label = [0; 7];
    let step = |action, job: &mut [u64], reply: &[u64], label: &mut [u8]| {
        xtc::xtc_transport_route(
            action,
            kind,
            remote,
            amount.is_some(),
            amount.unwrap_or_default(),
            label,
            job,
            reply,
        )
        .unwrap()
    };
    let op = step(0, &mut job, &[], &mut label);
    let missing = [
        "",
        "toolchain.offline",
        "toolchain.trust-unavailable",
        "toolchain.record-invalid",
        "toolchain.archive-unavailable",
    ][job[4] as usize];
    let bounds = [
        "",
        "toolchain.head-invalid",
        "toolchain.trust-invalid",
        "toolchain.record-invalid",
        "toolchain.archive-size",
        "toolchain.archive-truncated",
    ][job[5] as usize];
    let kind = std::str::from_utf8(&label[..job[11] as usize]).unwrap();
    let result = run(op, &object, kind, job[3], missing, bounds, job[6] != 0);
    let (status, n) = match &result {
        Err(_) => (1, 0),
        Ok(None) => (2, 0),
        Ok(Some(bytes)) => (0, bytes.len() as u64),
    };
    let reply = [job[1], status, n];
    assert_eq!(step(1, &mut job, &reply, &mut label), 0);
    match job[2] {
        0 | 1 => result,
        2 => Err(Refusal::new(bounds, reason(18, 0, ""))),
        _ => unreachable!(),
    }
}

pub(crate) fn error_response(
    kind: u32,
    linux: bool,
    general: &str,
    display: &str,
    label: &str,
    unavailable: &'static str,
    mut getenv: impl FnMut(&str) -> Option<std::ffi::OsString>,
) -> Refusal {
    use std::os::unix::ffi::OsStrExt;
    let mut msg = vec![0; label.len() + display.len() + 160];
    let mut fix = vec![0; 160];
    let mut lengths = [0; 2];
    let mut file = false;
    let mut dirs = std::ffi::OsString::new();
    let mut queried = false;
    let tag = loop {
        let tag = xtc::xtc_http_error(
            kind, linux, queried, file, general.as_bytes(), display.as_bytes(),
            dirs.as_bytes(), label.as_bytes(), &mut msg, &mut fix, &mut lengths,
        ).unwrap();
        if tag != 22 {
            break tag;
        }
        assert!(!queried);
        file = getenv(std::str::from_utf8(&msg[..lengths[0] as usize]).unwrap()).is_some();
        dirs = getenv(std::str::from_utf8(&fix[..lengths[1] as usize]).unwrap()).unwrap_or_default();
        queried = true;
    };
    let code = match tag {
        3 => unavailable,
        7 => "toolchain.origin-truncated",
        8 => "toolchain.origin-timeout",
        9 | 21 => "toolchain.origin-tls",
        19 => "toolchain.origin-connection",
        20 => "toolchain.origin-invalid",
        _ => panic!("unexpected error class {tag}"),
    };
    assert!(lengths[0] <= msg.len() as u64 && lengths[1] <= fix.len() as u64);
    msg.truncate(lengths[0] as usize);
    fix.truncate(lengths[1] as usize);
    Refusal {
        code,
        reason: String::from_utf8(msg).unwrap(),
        remedy: (!fix.is_empty()).then(|| String::from_utf8(fix).unwrap()),
    }
}
pub(crate) fn map_error(err: &ureq::Error, label: &str, unavailable: &'static str) -> Refusal {
    let mut general = "";
    let mut text = String::new();
    let kind = match err {
        ureq::Error::Timeout(_) => 0,
        ureq::Error::Tls(_) => 1,
        ureq::Error::Rustls(e) => {
            if let rustls::Error::General(s) = e {
                general = s;
            }
            text = e.to_string();
            2
        }
        ureq::Error::HostNotFound => 3,
        ureq::Error::ConnectionFailed => 4,
        ureq::Error::ConnectProxyFailed(_) => 5,
        ureq::Error::Io(e) => match e.kind() {
            ErrorKind::TimedOut => 6,
            ErrorKind::WouldBlock => 7,
            ErrorKind::ConnectionRefused => 8,
            ErrorKind::HostUnreachable => 9,
            ErrorKind::NetworkUnreachable => 10,
            ErrorKind::AddrNotAvailable => 11,
            ErrorKind::InvalidData => 12,
            _ => 13,
        },
        ureq::Error::BodyStalled => 14,
        ureq::Error::Protocol(_) => 15,
        ureq::Error::BadUri(_) => 16,
        _ => 17,
    };
    error_response(kind, cfg!(target_os = "linux"), general, &text, label, unavailable,
                   |key| std::env::var_os(key))
}

pub(crate) struct Certificates {
    der: Vec<u8>,
    spans: Vec<xtc::XtcSpan>,
}

impl Certificates {
    pub(crate) fn iter(&self) -> impl Iterator<Item = &[u8]> {
        self.spans.iter().map(|row| {
            let start = row.start as usize;
            &self.der[start..start + row.length as usize]
        })
    }
}

pub(crate) fn certificates(s: &[u8]) -> std::result::Result<Certificates, String> {
    let mut scratch = vec![0; s.len()];
    let mut der = vec![0; s.len()];
    let mut meta = [0; 3];
    let mut spans = vec![xtc::XtcSpan::default(); s.len() / 53];
    let tag = xtc::xtc_pem_certificates(s, &mut scratch, &mut der, &mut spans, &mut meta).unwrap();
    if tag != 0 {
        let mut text = vec![0; 128 + 5 * s.len()];
        let len = xtc::xtc_pem_error(tag, s, &meta, &mut text).unwrap();
        assert!(len != 0 && len <= text.len() as u64);
        text.truncate(len as usize);
        return Err(String::from_utf8(text).unwrap());
    }
    spans.truncate(meta[0] as usize);
    Ok(Certificates { der, spans })
}

pub(crate) fn bundle<R: Read>(
    object: &str,
    fix: &str,
    mut open: impl FnMut() -> std::result::Result<R, String>,
    mut clock: impl FnMut() -> Result<std::time::Duration>,
    mut sleep: impl FnMut(std::time::Duration),
) -> Result<Certificates> {
    let mut data = Vec::new();
    let mut file = None;
    let mut der = None;
    let mut timeout = None;
    let mut detail = String::new();
    let mut job = [0; 8];
    let mut reply = [0; 4];
    let mut action = 0;
    loop {
        let op = xtc::xtc_bundle_step(action, &mut job, &reply).unwrap();
        action = 1;
        reply = [job[1], 0, 0, job[6]];
        match op {
            0 => {
                assert!(file.is_none());
                if job[5] != 0 {
                    return Ok(der.unwrap());
                }
                if job[2] == 4 {
                    return Err(timeout.unwrap());
                }
                let mut dst = vec![0; object.len() + detail.len() + 64];
                let n =
                    xtc::xtc_bundle_reason(job[2], object.as_bytes(), detail.as_bytes(), &mut dst)
                        .unwrap();
                assert!(n > 0 && n <= dst.len() as u64);
                dst.truncate(n as usize);
                return Err(Refusal {
                    code: "toolchain.origin-tls",
                    reason: String::from_utf8(dst).unwrap(),
                    remedy: Some(fix.to_owned()),
                });
            }
            1 => match open() {
                Ok(f) => file = Some(f),
                Err(s) => {
                    detail = s;
                    reply[1] = 1;
                }
            },
            2 => {
                let pos = job[3] as usize;
                data.resize(pos + job[4] as usize, 0);
                match file.as_mut().unwrap().read(&mut data[pos..]) {
                    Ok(n) => reply[2] = n as u64,
                    Err(e) => {
                        reply[1] = match e.kind() {
                            ErrorKind::Interrupted => 2,
                            ErrorKind::WouldBlock => 3,
                            _ => {
                                detail = e.to_string();
                                1
                            }
                        }
                    }
                }
            }
            3 => match clock() {
                Err(e) => {
                    reply[1] = 1;
                    timeout = Some(e);
                }
                Ok(left) => reply[2] = left.as_nanos().try_into().unwrap_or(u64::MAX),
            },
            4 => sleep(std::time::Duration::from_nanos(job[4])),
            5 => match certificates(&data[..job[3] as usize]) {
                Ok(items) => der = Some(items),
                Err(s) => {
                    reply[1] = 1;
                    detail = s;
                }
            },
            6 => drop(file.take()),
            _ => panic!("bad CA request {op}"),
        }
    }
}

pub(crate) fn roots<T>(
    url: &str,
    label: &str,
    explicit: Option<&std::path::Path>,
    mac: bool,
    mut env: impl FnMut() -> Option<std::path::PathBuf>,
    mut read: impl FnMut(std::path::PathBuf, String, String) -> Result<T>,
) -> Result<Option<T>> {
    let presence = |p: Option<&std::path::Path>| match p {
        None => 0,
        Some(p) if p.as_os_str().is_empty() => 1,
        Some(_) => 2u32,
    };
    let mut job = [0; 7];
    let mut r = [0; 2];
    let mut action = 0;
    let mut setting = None;
    let mut held: Option<Result<T>> = None;
    loop {
        let op = xtc::xtc_roots_step(
            action,
            presence(explicit),
            url.as_bytes(),
            mac,
            &mut job,
            &r,
        )
        .unwrap();
        r[0] = job[1];
        action = 1;
        if op == 1 {
            setting = env();
            r[1] = presence(setting.as_deref()) as u64;
            continue;
        }
        if op == 0 {
            match job[2] {
                0 => return Ok(None),
                1 if job[6] == 1 => return held.take().unwrap().map(Some),
                4 => return held.take().unwrap().map(Some),
                2 | 3 => (),
                _ => panic!("bad CA result"),
            }
        } else {
            assert_eq!(op, 2);
        }
        let path = match job[5] {
            1 => explicit.unwrap(),
            2 => setting.as_deref().unwrap(),
            _ => unreachable!(),
        };
        let display = path.as_os_str().to_string_lossy();
        let mut sizes = [0; 2];
        let mut object = vec![0; label.len() + display.len() + 128];
        let mut remedy = vec![0; 128];
        assert!(xtc::xtc_roots_text(
            job[2],
            job[4],
            label.as_bytes(),
            display.as_bytes(),
            &mut object,
            &mut remedy,
            &mut sizes
        )
        .unwrap());
        object.truncate(sizes[0] as usize);
        remedy.truncate(sizes[1] as usize);
        let text = String::from_utf8(object).unwrap();
        let fix = String::from_utf8(remedy).unwrap();
        if op == 0 {
            return Err(Refusal {
                code: if job[2] == 3 {
                    "toolchain.origin-timeout"
                } else {
                    "toolchain.origin-tls"
                },
                reason: text,
                remedy: Some(fix),
            });
        }
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let raw = path.as_os_str().as_bytes();
        let mut file = vec![0; raw.len()];
        assert!(xtc::xtc_roots_text(10, job[4], &[], raw, &mut file, &mut [], &mut sizes).unwrap());
        file.truncate(sizes[0] as usize);
        let result = read(std::ffi::OsString::from_vec(file).into(), text, fix);
        r[1] = match &result {
            Ok(_) => 0,
            Err(e) if e.code == "toolchain.origin-timeout" => 1,
            Err(_) => 2,
        };
        held = Some(result);
    }
}

pub(crate) fn trusted_key(
    debug: bool,
    pin: Option<&str>,
    env: impl FnOnce() -> Option<String>,
) -> Result<[u8; 32]> {
    let mut key = [0; 32];
    let mut message = [0; 64];
    let mut read = |queried, v: Option<&str>| {
        xtc::xtc_release_pin(
            debug,
            queried,
            v.is_some(),
            v.unwrap_or_default().as_bytes(),
            &mut key,
            &mut message,
        )
        .unwrap()
    };
    let mut n = read(false, pin);
    if n == 1 {
        n = read(true, env().as_deref());
    }
    if n == 0 {
        return Ok(key);
    }
    assert!(n > 1);
    Err(Refusal::new(
        "toolchain.key-unavailable",
        String::from_utf8(message[..n as usize].to_vec()).unwrap(),
    ))
}
pub(crate) fn unix_time(negative: bool, d: std::time::Duration) -> Result<u64> {
    let mut seconds = [0];
    let mut message = [0; 64];
    let n = xtc::xtc_release_time(
        negative,
        d.as_secs(),
        d.subsec_nanos(),
        &mut seconds,
        &mut message,
    )
    .unwrap();
    if n == 0 {
        return Ok(seconds[0]);
    }
    Err(Refusal::new(
        "toolchain.clock-invalid",
        String::from_utf8(message[..n as usize].to_vec()).unwrap(),
    ))
}
pub(crate) fn observe(
    debug: bool,
    exists: impl FnOnce() -> bool,
    operation: &str,
    kind: &str,
    count: usize,
) -> Option<String> {
    let mut dst = Vec::new();
    let call = |queried, present, buf: &mut [u8]| {
        xtc::xtc_release_observe(
            debug,
            queried,
            present,
            operation.as_bytes(),
            kind.as_bytes(),
            count as u64,
            buf,
        )
        .unwrap()
    };
    let mut n = call(false, false, &mut dst);
    if n == 1 {
        dst.resize(operation.len() + kind.len() + 32, 0);
        n = call(true, exists(), &mut dst);
    }
    if n == 0 {
        return None;
    }
    assert!(n > 1 && n <= dst.len() as u64);
    dst.truncate(n as usize);
    Some(String::from_utf8(dst).unwrap())
}

pub(crate) fn attempt(
    optional: bool,
    label: &str,
    unavailable: &'static str,
    mut effect: impl FnMut(u32, &[u64]) -> Result<Option<Vec<u8>>>,
) -> Result<Option<Vec<u8>>> {
    let mut job = [0; 7];
    let mut reply = [0; 2];
    let mut action = 0;
    let mut result = Ok(None);
    loop {
        let op = xtc::xtc_http_attempt(action, optional, &mut job, &reply).unwrap();
        if op == 0 {
            return match job[2] {
                0 | 1 | 10 => result,
                3 => Err(Refusal::new(unavailable, reason(3, 0, label))),
                _ => panic!("bad HTTP result"),
            };
        }
        assert!((1..=6).contains(&op));
        result = effect(op, &job[4..]);
        action = 1;
        reply = [
            job[1],
            match &result {
                Err(_) => 1,
                Ok(None) if op == 6 => 2,
                _ => 0,
            },
        ];
    }
}

// Each owner and each worker has private K storage. The OS handle is
// a separate field, dropped before this binding even after a timeout.
pub(crate) struct Binding([u64; 8]);

impl Binding {
    pub(crate) fn new(remote: bool, allow: bool, dev: bool) -> Self {
        let mut words = [0; 8];
        let input = [4, remote as u8, allow as u8, dev as u8];
        assert_eq!(xtc::xtc_transport_step(0, &input, &mut words, &mut [], &[]).unwrap(), 0);
        Self(words)
    }
    pub(crate) fn check(&self, remote: bool) -> (bool, bool) {
        let mut view = self.0;
        let input = [4, remote as u8, 0, 0];
        assert_eq!(xtc::xtc_transport_step(1, &input, &mut view, &mut [], &[]).unwrap(), 0);
        (view[4] != 0, view[5] != 0)
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        let input = [4, (self.0[0] == 2) as u8, 0, 0];
        assert_eq!(xtc::xtc_transport_step(2, &input, &mut self.0, &mut [], &[]).unwrap(), 0);
    }
}

pub(crate) fn source_path(path: &std::path::Path) -> std::path::PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut input = vec![5];
    input.extend_from_slice(path.as_os_str().as_bytes());
    let mut bytes = vec![0; input.len()-1];
    assert_eq!(xtc::xtc_transport_step(0, &input, &mut [], &mut bytes, &[]).unwrap(), 0);
    std::ffi::OsString::from_vec(bytes).into()
}
