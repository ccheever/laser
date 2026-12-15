// Added only to an oracle copy. Preserve the runner's returned value and
// attach the Rust test thread name to each complete input and output.
use std::io::Write;
use std::sync::Mutex;
static LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn save(line: String) {
    let _guard = LOCK.lock().unwrap();
    let mut trace = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("DRAW_CAPTURE").unwrap())
        .unwrap();
    writeln!(
        trace,
        "{}\t{line}",
        std::thread::current().name().unwrap_or("-")
    )
    .unwrap();
}
