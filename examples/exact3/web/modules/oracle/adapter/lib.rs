#[allow(dead_code)]
pub mod k {
    include!(env!("BINDINGS"));
}

pub fn attach(enabled: bool, text: String) -> Result<String, String> {
    let mut dst = vec![0; text.len() + 128];
    let n = k::web_world_wire(enabled.into(), text.as_bytes(), &mut dst).unwrap();
    let fail = n == -5;
    let n = if fail {
        dst.resize(256, 0);
        k::web_world_wire_error(&mut dst).unwrap()
    } else {
        n
    };
    dst.truncate(n.try_into().unwrap());
    let result = String::from_utf8(dst).unwrap();
    if fail {
        Err(result)
    } else {
        Ok(result)
    }
}

pub fn observed(entry: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("MODULES_TRACE") {
        let line = format!(
            "{}\t{}\n",
            std::thread::current().name().unwrap_or("-"),
            entry
        );
        // MODULES_TRACE is constant for the lifetime of a test executable.
        // Keep one descriptor per thread. Emit every call in one append.
        thread_local! {
            static TRACE: std::cell::OnceCell<std::fs::File> = const { std::cell::OnceCell::new() };
        }
        TRACE.with(|slot| {
            let mut file = slot.get_or_init(|| {
                std::fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(path)
                    .unwrap()
            });
            file.write_all(line.as_bytes()).unwrap();
        });
    }
}

pub fn table<'a>(items: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    for s in items {
        bytes.extend_from_slice(s.as_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    (bytes, ends)
}

pub fn text(entry: &str, mut write: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut buf = vec![0; 256];
    loop {
        let n = write(&mut buf).unwrap();
        if n == -1 {
            buf.resize(grow(buf.len()), 0);
            continue;
        }
        buf.truncate(n.try_into().unwrap());
        observed(entry);
        return String::from_utf8(buf).unwrap();
    }
}

#[path = "../../../shared/adapter/file_map.rs"]
pub mod files;
pub mod publication;

// Never request a slice length that cannot cross the K binding.
pub fn grow(size: usize) -> usize {
    assert!(size < u32::MAX as usize, "output exceeds the K slice limit");
    size.saturating_mul(2).clamp(1, u32::MAX as usize)
}
