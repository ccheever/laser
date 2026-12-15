include!(concat!(env!("PORT_DIR"), "/oracle/bounds.rs"));
include!(concat!(env!("PORT_DIR"), "/oracle/paths.rs"));
pub(crate) mod k {
    include!(env!("BINDINGS"));
}
use std::collections::{BTreeMap, BTreeSet};
pub fn source_lines(file: &str, text: &str) -> usize {
    usize::try_from(k::pt_lines(file.as_bytes(), text.as_bytes()).unwrap()).unwrap()
}
pub fn is_counted(file: &str) -> bool {
    k::pt_counted(file.as_bytes()).unwrap()
}
fn call(op: u32, a: &str, z: &str, msg: &str, ret: &str, files: &str) -> Result<String, String> {
    let mut cap = wire_capacity([a.len(), z.len(), msg.len(), ret.len(), files.len()])?;
    loop {
        let words = event_capacity(cap)?;
        let mut dst = vec![0; cap + 1024];
        let n = k::pt_run(
            op,
            a.as_bytes(),
            z.as_bytes(),
            msg.as_bytes(),
            ret.as_bytes(),
            files.as_bytes(),
            &mut vec![0; cap * 2],
            &mut vec![0; cap],
            &mut vec![0; words],
            &mut vec![0; cap],
            &mut dst,
        )
        .unwrap();
        if n == u64::MAX {
            cap = cap.checked_mul(2).ok_or("output capacity overflow")?;
            continue;
        }
        dst.truncate(usize::try_from(n & u64::from(u32::MAX)).unwrap());
        let s = String::from_utf8(dst).unwrap();
        return if n >> 32 == 0 { Ok(s) } else { Err(s) };
    }
}
pub fn validate(text: &str) -> Result<(), String> {
    call(1, "", text, "", "", "").map(drop)
}
pub fn transition(a: &str, z: &str) -> Result<(), String> {
    call(3, a, z, "", "", "").map(drop)
}
fn limits(s: &str) -> BTreeMap<String, usize> {
    let mut fields = s.split_terminator('\0');
    std::iter::from_fn(|| Some((unescape(fields.next()?), fields.next()?.parse().unwrap())))
        .collect()
}
pub fn ceilings(text: &str) -> Result<BTreeMap<String, usize>, String> {
    call(2, "", text, "", "", "").map(|s| limits(&s))
}
pub fn ceiling(row: toml::Table) -> Result<Option<usize>, &'static str> {
    let text = toml::to_string(&row).unwrap();
    match call(0, "", &text, "", "", "") {
        Ok(s) => Ok(s.parse().ok()),
        Err(s) if s.starts_with("ceiling sum") => Err("ceiling sum must fit a nonnegative count"),
        Err(s) if s.starts_with("state a nonnegative") => {
            Err("state a nonnegative base and distinct [integer, reason] growths")
        }
        Err(_) => Err("piece table exceeds ABI capacity"),
    }
}
pub struct Revision {
    query: [String; 4],
    pub checked_ceilings: BTreeMap<String, usize>,
    pub failures: Vec<String>,
}
impl Revision {
    pub fn source_owner(&self, file: &str) -> Option<&str> {
        let [a, z, msg, ret] = &self.query;
        let output = call(4, a, z, msg, ret, &format!("{}\0", escape(file))).unwrap();
        let key = output.splitn(3, '\x01').nth(2)?.strip_suffix('\0')?;
        // Only a raw 0x01 is absent. A real 0x01 is escaped on the wire.
        if key == "\x01" {
            return None;
        }
        self.checked_ceilings
            .get_key_value(&unescape(key))
            .map(|p| p.0.as_str())
    }
}
pub fn revision_transition(a: &str, z: &str, msg: &str) -> Result<Revision, String> {
    revision_transition_retiring(a, z, msg, &BTreeSet::new())
}
pub fn revision_transition_retiring(
    a: &str,
    z: &str,
    msg: &str,
    retired: &BTreeSet<&str>,
) -> Result<Revision, String> {
    let ret = retired
        .iter()
        .map(|s| format!("{}\0", escape(s)))
        .collect::<String>();
    let data = call(4, a, z, msg, &ret, "")?;
    let mut parts = data.splitn(3, '\x01');
    let failures = parts
        .next()
        .unwrap()
        .split_terminator('\0')
        .map(unescape)
        .collect();
    let checked_ceilings = limits(parts.next().unwrap());
    Ok(Revision {
        query: [a.into(), z.into(), msg.into(), ret],
        checked_ceilings,
        failures,
    })
}
