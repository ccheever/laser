use super::*;
use std::fmt::Write as _;

fn hex(bytes: impl AsRef<[u8]>) -> String {
    // A dash is outside the hex alphabet and keeps empty final fields visible.
    if bytes.as_ref().is_empty() {
        return "-".to_owned();
    }
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn targets() -> Vec<String> {
    let mut inputs: Vec<String> = [
        "",
        "_",
        "_blAnK",
        "_Self",
        "_PARENT",
        "_top",
        "_other",
        "window-",
        "window-0",
        "window-9",
        "window-:",
        "window-/",
        "window-01",
        "window-1a",
        "window-１",
        "Window-0",
        "window-\0",
        "💡",
        "_blank ",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let mut state = 0x5e34_u32;
    for _ in 0..48 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push(format!(
            "window-{}{}",
            state >> 16,
            (state as u8 & 127) as char
        ));
    }
    inputs
}

#[test]
fn collect_values() {
    let mut buf = String::new();
    for t in targets() {
        writeln!(buf, "target\t{}\t{}", hex(&t), target_literal(&t)).unwrap();
    }
    syntax_cases(&mut buf);
    style_cases(&mut buf);
    overflow_cases(&mut buf);
    height_cases(&mut buf);
    edit_cases(&mut buf);
    box_cases(&mut buf);
    flex_cases(&mut buf);
    admission_cases(&mut buf);
    fields_cases(&mut buf);
    describe_cases(&mut buf);
    guard_cases(&mut buf);
    position_cases(&mut buf);
    binding_cases(&std::env::var("CL_VALUES_VECTORS").unwrap());
    std::fs::write(std::env::var("CL_VALUES_VECTORS").unwrap(), buf).unwrap();
}
