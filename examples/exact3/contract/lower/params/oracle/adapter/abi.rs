pub fn pairs<'a>(rows: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<u8> {
    let mut data = Vec::new();
    for (k, v) in rows {
        data.extend(u32::try_from(k.len()).unwrap().to_le_bytes());
        data.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
        data.extend(k.as_bytes());
        data.extend(v.as_bytes());
    }
    data
}

pub fn flags(glue: (bool, bool), q: Option<char>) -> u32 {
    (glue.0 as u32) | ((glue.1 as u32) << 1) | ((q.unwrap_or_default() as u32) << 8)
}

pub fn quote(q: u32) -> Option<char> {
    char::from_u32(q).filter(|&c| c != '\0')
}

pub fn string(mut dst: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn trace(name: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("CL_PARAMS_TRACE") {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        f.write_all(format!("{name}\n").as_bytes()).unwrap();
    }
}

// Instrumentation only. Count one observation per process and entry,
// without doing any I/O in the steady state.
#[macro_export]
macro_rules! trace_once {
    ($name:expr) => {{
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| $crate::trace($name));
    }};
}
