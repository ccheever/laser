use crate::{xtc, Component, Refusal, Result, Use, ALLOWED_PARTS};
use std::sync::OnceLock;

pub(crate) fn parts(usage: Use) -> &'static [&'static str] {
    static SLOTS: [OnceLock<[&'static str; 2]>; 7] = [const { OnceLock::new() }; 7];
    let mut ids = [0; 2];
    let n = xtc::xtc_parts_for(usage as u32, &mut ids).unwrap() as usize;
    let mut row = [""; 2];
    for i in 0..n {
        row[i] = ALLOWED_PARTS[ids[i] as usize - 1];
    }
    let stored = SLOTS[usage as usize].get_or_init(|| row);
    assert_eq!(stored, &row);
    &stored[..n]
}
pub(crate) fn entry(component: Component, target: &str) -> &'static str {
    static SLOTS: [OnceLock<String>; 16] = [const { OnceLock::new() }; 16];
    let mut text = [0; 32];
    let r = xtc::xtc_archive_entry(component as u32, target.as_bytes(), &mut text).unwrap();
    let value = std::str::from_utf8(&text[..r as u32 as usize]).unwrap();
    let stored = SLOTS[(r >> 32) as usize].get_or_init(|| value.to_owned());
    assert_eq!(stored, value);
    stored
}
pub(crate) fn digest(bytes: &[u8]) -> String {
    let mut dst = [0; 64];
    assert!(xtc::xtc_archive_digest(bytes, &mut dst).unwrap());
    String::from_utf8(dst.to_vec()).unwrap()
}
pub(crate) fn compress(
    raw: &[u8],
    limit: u64,
    gzip: impl FnOnce(&[u8]) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let mut reason = [0; 128];
    let mut bytes: Option<Vec<u8>> = None;
    let mut run = Some(gzip);
    loop {
        let tag = xtc::xtc_archive_compress(
            bytes.as_deref().unwrap_or(raw),
            bytes.is_some(),
            limit,
            &mut reason,
        )
        .unwrap();
        match tag {
            0 => return Ok(bytes.unwrap()),
            1 => bytes = Some(run.take().unwrap()(raw)?),
            n => {
                return Err(Refusal::new(
                    "toolchain.archive-size",
                    String::from_utf8(reason[..n as usize].to_vec()).unwrap(),
                ))
            }
        }
    }
}
pub(crate) fn show(name: &str, mut present: impl FnMut(u32) -> bool) -> bool {
    let mut op = 0;
    let mut observed = false;
    loop {
        op = xtc::xtc_parts_directory(name.as_bytes(), op, observed).unwrap();
        match op {
            0 => return false,
            1 | 2 => observed = present(op),
            3 => return true,
            _ => panic!("invalid directory step"),
        }
    }
}

fn names(m: &crate::Manifest) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let mut ends = Vec::with_capacity(m.files.len());
    for name in m.files.keys() {
        data.extend_from_slice(name.as_bytes());
        ends.push(data.len().try_into().expect("manifest byte loan"));
    }
    (data, ends)
}

pub(crate) fn windows(m: &crate::Manifest) -> Result<()> {
    let (names, ends) = names(m);
    let mut upper = vec![0; names.len() * 4];
    let mut cuts = vec![0; ends.len()];
    let mut slots = vec![0; ends.len() * 4];
    let mut range = [0; 2];
    let tag =
        xtc::xtc_archive_windows(&names, &ends, &mut upper, &mut cuts, &mut slots, &mut range)
            .unwrap();
    let bytes = match tag {
        0 => return Ok(()),
        1 => &names,
        2 => &upper,
        _ => panic!("malformed archive loans"),
    };
    let reason = std::str::from_utf8(&bytes[range[0] as usize..range[1] as usize]).unwrap();
    Err(Refusal::new("toolchain.unsafe-path", reason))
}

fn mismatch(bytes: &[u8], reason: usize) -> Refusal {
    let (why, fix) = bytes.split_at(reason);
    Refusal {
        code: "toolchain.manifest-mismatch",
        reason: std::str::from_utf8(why).unwrap().into(),
        remedy: (!fix.is_empty()).then(|| std::str::from_utf8(fix).unwrap().into()),
    }
}

pub(crate) fn validate(m: &crate::Manifest, host: Option<&str>) -> Result<()> {
    let c = m.component as u32;
    let t = m.target.as_bytes();
    let plan = |dst: &mut [u8]| {
        xtc::xtc_archive_plan(
            c,
            t,
            host.unwrap_or_default().as_bytes(),
            host.is_some(),
            cfg!(windows),
            dst,
        )
        .unwrap()
    };
    let mut reason = [0; 256];
    match plan(&mut reason) {
        0 => (),
        1 => windows(m)?,
        lengths => {
            assert_ne!(lengths, u64::MAX);
            let end = lengths as u32 as usize;
            let n = end + (lengths >> 32) as usize;
            if n <= reason.len() {
                return Err(mismatch(&reason[..n], end));
            }
            let mut text = vec![0; n];
            assert_eq!(plan(&mut text), lengths);
            return Err(mismatch(&text, end));
        }
    }
    let (names, ends) = names(m);
    let mut pins = Vec::new();
    let mut cuts = Vec::new();
    let mut sizes = Vec::new();
    for (name, part) in &m.parts {
        for value in [name, &part.sha256] {
            pins.extend_from_slice(value.as_bytes());
            cuts.push(u32::try_from(pins.len()).unwrap());
        }
        sizes.push(part.archive_bytes);
    }
    let n = xtc::xtc_archive_manifest(
        m.version,
        c,
        m.commit.as_bytes(),
        t,
        &names,
        &ends,
        &pins,
        &cuts,
        &sizes,
        &mut reason,
    )
    .unwrap() as usize;
    if n == 0 {
        Ok(())
    } else {
        Err(mismatch(&reason[..n], n))
    }
}

pub fn bootstrap(
    raw: Vec<std::ffi::OsString>,
    target: &str,
    windows: bool,
    os: &str,
    arch: &str,
) -> Result<(u32, [u32; 4], Vec<String>, String)> {
    let mut args = Vec::new();
    let mut ends = Vec::with_capacity(raw.len());
    for arg in &raw {
        args.extend_from_slice(arg.as_encoded_bytes());
        ends.push(u32::try_from(args.len()).unwrap());
    }
    let mut plan = [0; 4];
    let mut text = vec![0; 384 + os.len() + arch.len()];
    let op = xtc::xtc_bootstrap(
        &args,
        &ends,
        !target.is_empty(),
        windows,
        os.as_bytes(),
        arch.as_bytes(),
        &mut plan,
        &mut text,
    )
    .unwrap();
    text.truncate(plan[0] as usize);
    let message = String::from_utf8(text).unwrap();
    let code = match op {
        1..=10 => {
            let decoded = raw.into_iter().map(|s| s.into_string().unwrap()).collect();
            return Ok((op, plan, decoded, message));
        }
        11 => "toolchain.argument-encoding",
        12 => "toolchain.unsupported-host",
        13 => "toolchain.usage",
        _ => panic!("bad bootstrap ABI"),
    };
    Err(Refusal::new(code, message))
}

pub(crate) fn pin(manifest: &serde_json::Value) -> Result<String> {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    let mut strings = Vec::new();
    if let Some(map) = manifest.as_object() {
        for (k, v) in map {
            let string = v.as_str();
            strings.push(u8::from(string.is_some()));
            for s in [k.as_str(), string.unwrap_or_default()] {
                data.extend_from_slice(s.as_bytes());
                ends.push(u32::try_from(data.len()).unwrap());
            }
        }
    }
    let mut dst = [0; 64];
    let n = xtc::xtc_archive_pin(&data, &ends, &strings, &mut dst).unwrap() as usize;
    match n {
        0 => Ok(String::from_utf8(dst.to_vec()).unwrap()),
        255 => panic!("bad app manifest loan"),
        _ => Err(Refusal::new(
            "toolchain.pin-invalid",
            std::str::from_utf8(&dst[..n]).unwrap(),
        )),
    }
}

pub(crate) fn append_record(
    tar: &mut Vec<u8>,
    name: &str,
    data: &[u8],
    exec: bool,
    finish: bool,
) -> Result<()> {
    let emit =
        |dst: &mut [u8]| xtc::xtc_archive_tar(name.as_bytes(), data, exec, finish, dst).unwrap();
    let n = emit(&mut []);
    if n >> 63 != 0 {
        let mut reason = vec![0; n as u32 as usize];
        assert_eq!(n, emit(&mut reason));
        return Err(Refusal::new(
            "toolchain.io",
            String::from_utf8(reason).unwrap(),
        ));
    }
    if n == 0 || n > u32::MAX as u64 {
        return Err(Refusal::new("toolchain.io", "invalid tar record"));
    }
    let at = tar.len();
    tar.resize(at + n as usize, 0);
    assert_eq!(n, emit(&mut tar[at..]));
    Ok(())
}

fn map_rows<'a>(
    rows: impl Iterator<Item = (&'a String, &'a String, u64, bool)>,
) -> (Vec<u8>, Vec<u64>) {
    let mut data = Vec::new();
    let mut fields = Vec::new();
    for (key, hash, size, executable) in rows {
        data.extend_from_slice(key.as_bytes());
        fields.push(data.len() as u64);
        data.extend_from_slice(hash.as_bytes());
        fields.extend([data.len() as u64, size, u64::from(executable)]);
    }
    (data, fields)
}

pub(crate) fn encode(m: &crate::Manifest) -> Result<Vec<u8>> {
    let (keys, items) = map_rows(
        m.files
            .iter()
            .map(|(name, f)| (name, &f.sha256, f.bytes, f.executable)),
    );
    let (pins, parts) = map_rows(
        m.parts
            .iter()
            .map(|(name, p)| (name, &p.sha256, p.archive_bytes, false)),
    );
    let emit = |dst: &mut [u8]| {
        xtc::xtc_archive_json(
            m.version,
            m.component as u32,
            m.commit.as_bytes(),
            m.target.as_bytes(),
            &keys,
            &items,
            &pins,
            &parts,
            dst,
        )
        .unwrap()
    };
    let capacity = emit(&mut []);
    if capacity == 0 || capacity > u32::MAX as u64 {
        return Err(Refusal::new("toolchain.io", "manifest exceeds byte loan"));
    }
    let mut out = vec![0; capacity as usize];
    let n = emit(&mut out);
    assert!(n > 0 && n <= capacity);
    out.truncate(n as usize);
    Ok(out)
}
