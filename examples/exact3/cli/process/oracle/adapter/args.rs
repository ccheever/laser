use crate::{bridge::library as k, parse::Reader};
use exact_diag::Diagnostic;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
pub(crate) struct Words {
    pub json: bool,
    pub strict: bool,
    pub verb: usize,
    pub argv: Vec<String>,
    pub findings: Vec<Diagnostic>,
}
pub(crate) fn arguments(args: &[OsString]) -> Words {
    let mut raw = Vec::with_capacity(4 + 8 * args.len());
    raw.extend(u32::try_from(args.len()).unwrap().to_le_bytes());
    for arg in args {
        raw.extend(u32::try_from(arg.len()).unwrap().to_le_bytes());
        raw.extend(arg.as_bytes());
    }
    from_packet(&raw, args.len())
}
pub(crate) fn from_packet(raw: &[u8], n: usize) -> Words {
    let mut line = vec![0; 3 * raw.len() + 16];
    let mut bad = vec![0; n];
    let mut dst = vec![0; line.len() + 64];
    let mut used = k::xcli_os_args(raw, &mut line, &mut bad, &mut dst).unwrap();
    if used > dst.len() as i64 {
        dst.resize(used as usize, 0);
        used = k::xcli_os_args(raw, &mut line, &mut bad, &mut dst).unwrap();
    }
    let mut r = Reader(&dst[..usize::try_from(used).unwrap()]);
    let words = Words {
        json: r.num() != 0,
        strict: r.num() != 0,
        verb: r.num(),
        argv: (0..r.num()).map(|_| r.text()).collect(),
        findings: (0..r.num()).map(|_| r.diag()).collect(),
    };
    assert!(r.0.is_empty());
    words
}
