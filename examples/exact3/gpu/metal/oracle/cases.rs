// Passive input tap in a separate test build. The test file stays byte-identical.
// The validation parent starts two children with the same test thread name.
use super::*;
use std::io::Write;

fn record(kind: u8, a: u64, b: u64, payload: &[u8]) {
    let thread = std::thread::current();
    let name = thread.name().unwrap().strip_prefix("tests::").unwrap();
    let child = std::env::var("EXACT_METAL_VALIDATED_CHILD").unwrap_or_default();
    let path = std::path::PathBuf::from(std::env::var_os("GM_CASES").unwrap())
        .join(format!("{name}.{child}.bin"));
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    file.write_all(&[kind]).unwrap();
    for word in [a, b, payload.len() as u64] {
        file.write_all(&word.to_le_bytes()).unwrap();
    }
    file.write_all(payload).unwrap();
}

pub(super) fn frame(id: SubmissionId, frame: &Frame) {
    record(
        1,
        id.0,
        frame.commands.len() as u64,
        &exact_gpu_device::encode(frame),
    );
}

pub(super) fn caps(supported: Capabilities, requested: Capabilities) {
    record(
        2,
        supported.0.into(),
        requested.0.into(),
        &[supported.contains(requested) as u8],
    );
}

pub(super) fn ticks(start: u64, end: u64, readings: [u64; 4]) {
    if std::thread::current().name()
        == Some("tests::timestamp_tick_conversion_rejects_error_value_and_degenerate_calibration")
    {
        record(
            3,
            start,
            end,
            &readings
                .into_iter()
                .flat_map(u64::to_le_bytes)
                .collect::<Vec<_>>(),
        );
    }
}

#[allow(dead_code)]
pub(crate) fn hit(operation: &str) {
    let thread = std::thread::current();
    let Some(name) = thread.name().and_then(|s| s.strip_prefix("tests::")) else {
        return;
    };
    let child = std::env::var("EXACT_METAL_VALIDATED_CHILD").unwrap_or_default();
    let path = std::path::PathBuf::from(std::env::var_os("GM_CASES").unwrap())
        .join(format!("{name}.{child}.calls"));
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(file, "{operation}").unwrap();
}
