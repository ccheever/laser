
// Test-only code in the Cargo adapter. Only successful returns from the
// native ABI count. A stock implementation or calls from unrelated owners
// cannot satisfy this check.
#[track_caller]
fn completed(op: u32) {
    trace(op, std::panic::Location::caller().file(), 0);
}

fn trace(op: u32, file: &str, bit: u8) {
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};
    static TRACE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let owner = match op {
        10 | 11 => "view-arms.rs",
        20..=28 => "component_factories.rs",
        73 if file.ends_with("markup-row.rs") => "markup-row.rs",
        66..=70 | 73 | 74 => "shapes.rs",
        75 => "markup.rs",
        71 => "markup-row.rs",
        _ => return,
    };
    if !file.ends_with(owner) {
        return;
    }
    let trace = TRACE.get_or_init(|| {
        std::env::var_os("WEB_SHAPES_COMPLETED").map(|path| {
            Mutex::new(std::fs::OpenOptions::new().append(true).open(path).unwrap())
        })
    });
    if let Some(file) = trace {
        file.lock().unwrap().write_all(&[bit | op as u8]).unwrap();
    }
}
