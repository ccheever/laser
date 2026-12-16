// Observation hook in a scratch copy, before device validation. Keep refused frames.
pub(super) fn observe(frame: &Frame) {
    use std::io::Write;
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    let path = std::path::Path::new(env!("TMPDIR")).join("frames").join(name);
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let mut tags = String::new();
    for cmd in &frame.commands {
        let tag = match cmd {
            Command::SetIndexBuffer(_, format, _, size) => {
                let wide = *format == IndexFormat::Uint32;
                let max = (size / index_bytes(*format)).min(u32::MAX as u64);
                writeln!(out, "gm_resources_limit(wide: {wide}, size: {size})=={max}").unwrap();
                16
            }
            Command::DrawIndexedIndirect(..) => 22,
            _ => 0,
        };
        tags.push_str(&format!("\\x{tag:02x}"));
    }
    let count = count_indexed_indirect(&frame.commands);
    writeln!(out, "gm_indirect_count(b\"{tags}\")=={count}").unwrap();
}
