use exact_module_door::streams::HostClockMode;
use exact_pkg_keyboard::*;
use std::hint::black_box;
fn main() {
    let mut keyboard = KeyboardSession::new(HostClockMode::GraphicalFrame);
    let start = std::time::Instant::now();
    let mut checksum = 0;
    for f in 0..4096u64 {
        for p in 0..32 {
            let item = KeyboardMetrics {
                visible: true,
                height_px: 100 + ((f + p) % 200) as u32,
                duration_ms: 250,
                curve: KeyboardCurve::IosKeyboardSpring,
                focused_field_id: None,
            };
            assert!(keyboard.push_metrics(black_box(f * 16 + p), black_box(item)));
        }
        checksum += black_box(keyboard.drain_on_frame().unwrap()).height_px as u64;
    }
    let elapsed = start.elapsed().as_nanos();
    // wait4 would include the launcher's pre-exec maximum.
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak = status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("0");
    println!("{elapsed} {checksum} {peak}");
}
