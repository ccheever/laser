#[path = "admission.rs"]
mod judge;
use std::io::{Read, Write};
fn bytes(out: &mut Vec<u8>, s: &str) {
    out.extend((s.len() as u32).to_le_bytes());
    out.extend(s.as_bytes());
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut inputs = Vec::new();
    std::io::stdin().read_to_end(&mut inputs).unwrap();
    let mut rest = &inputs[..];
    let mut out = Vec::new();
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let r = std::str::from_utf8(&rest[4..4 + n]).unwrap();
        rest = &rest[4 + n..];
        bytes(&mut out, r);
        let mut e = judge::frame_bar::Evidence::default();
        for line in r.lines() {
            e.row(line);
        }
        for i in 0..6 {
            let w = e.work(i / 2, i % 2);
            let line = w.said(
                &format!("process {}", i / 2 + 1),
                judge::VULKAN_FRAMES[i % 2],
            );
            bytes(&mut out, &line);
        }
        match std::panic::catch_unwind(|| (judge::findings(r), judge::vulkan(r))) {
            Ok((f, j)) => {
                for set in [f, j.findings, j.readings] {
                    bytes(&mut out, &set.join("\n"));
                }
            }
            Err(_) => {
                for _ in 0..3 {
                    bytes(&mut out, "!panic");
                }
            }
        }
    }
    std::io::stdout().write_all(&out).unwrap();
}
