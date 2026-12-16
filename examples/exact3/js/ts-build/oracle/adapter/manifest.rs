use crate::BundleManifest;
use ts_k_ffi::driver::ffi;
struct Columns {
    text: Vec<u8>,
    cuts: Vec<u32>,
    sizes: Vec<u64>,
}
impl Columns {
    fn new() -> Self {
        Self {
            text: Vec::new(),
            cuts: vec![0],
            sizes: Vec::new(),
        }
    }
    fn push(&mut self, s: &str) {
        self.text.extend_from_slice(s.as_bytes());
        self.cuts.push(self.text.len().try_into().unwrap());
    }
    fn pack(m: &BundleManifest) -> Self {
        let mut v = Self::new();
        v.push(&m.bundle_sha256);
        for tool in [Some(&m.tools.bundler), m.tools.checker.as_ref()] {
            v.push(tool.map_or("", |t| &t.name));
            v.push(tool.map_or("", |t| &t.version));
            v.push(tool.map_or("", |t| &t.sha256));
        }
        for item in &m.exports {
            v.push(item);
        }
        for item in &m.modules {
            v.push(&item.path);
            v.push(&item.origin);
            v.sizes.push(item.bytes_in_output);
        }
        for item in &m.defined_env {
            v.push(item);
        }
        v
    }
    fn names(a: &[String], b: &[String], local: bool) -> Self {
        let mut v = Self::new();
        for item in a {
            v.push(item);
        }
        if local {
            v.push("__exactLocalPump");
        }
        for item in b {
            v.push(item);
        }
        v
    }
}
pub(super) fn publish(m: &BundleManifest) -> String {
    let v = Columns::pack(m);
    let (start, end) = m
        .export_range
        .as_ref()
        .map_or((0, 0), |r| (r.start as u64, r.end as u64));
    let mut dst = vec![0; 1024 + v.text.len()];
    loop {
        let n = ffi::ts_manifest(
            &v.text,
            &v.cuts,
            &v.sizes,
            m.exports.len().try_into().unwrap(),
            m.export_range.is_some(),
            start,
            end,
            m.uses_intl,
            m.tools.checker.is_some(),
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
pub(super) fn difference(a: &[String], b: &[String], local: bool) -> Option<String> {
    let v = Columns::names(a, b, local);
    let mut dst = vec![0; 256 + v.text.len() + 2 * v.cuts.len()];
    let n = ffi::ts_exports(
        &v.text,
        &v.cuts,
        (a.len() + usize::from(local)).try_into().unwrap(),
        &mut vec![0; v.cuts.len()],
        &mut dst,
    )
    .unwrap();
    dst.truncate(n.try_into().unwrap());
    (n != 0).then(|| String::from_utf8(dst).unwrap())
}
