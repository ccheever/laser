"""Count completed ABI calls, and let a negative control alter each K reply.

Only the differential executables link this copy. Cargo and the benchmark
use the original generated bindings.
"""
from pathlib import Path
import re

code = Path("abi/joined.rs").read_text()
hooks = {
    "cs_steps_parse_utf8": ("op", "out_ret.status=501; out_ret.value=pos;"),
    "cs_is_launch": ("6", "out_ret=!out_ret;"),
    "cs_same_launch": ("7", "out_ret=!out_ret;"),
    "cs_launch_word": ("8", "out_ret=0;"),
}
for name, (entry, fault) in hooks.items():
    pattern = r"let st = unsafe \{ laser_" + name + r"\(.*?\};\s*LaserError::from_status\(st\)\?;"
    code, count = re.subn(pattern, lambda m: m[0] +
        f"\n    if super::record_call({entry}) {{ {fault} }}", code, flags=re.S)
    assert count == 1, name
code += """
thread_local! {
    static HITS: std::cell::Cell<[usize;9]> = const {std::cell::Cell::new([0;9])};
    static FAULT: std::cell::Cell<u32> = const {std::cell::Cell::new(99)};
}
fn record_call(op: u32) -> bool {
    let mut hits = HITS.get();
    hits[op as usize] += 1;
    HITS.set(hits);
    FAULT.get() == op
}
pub fn completed_calls() -> [usize;9] { HITS.replace([0;9]) }
pub fn change_reply(op: u32) { FAULT.set(op) }
"""
Path("measured.rs").write_text(code)
