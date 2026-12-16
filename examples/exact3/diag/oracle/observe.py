"""Instrument a scratch copy of compiler bindings, immediately after each FFI call."""
from pathlib import Path
import re
import sys

src, dst = map(Path, sys.argv[1:])
text = src.read_text()
ops = {'dg_queue': 'op', 'dg_run': 'op', 'dg_typed': 'op', 'dg_compile': 'op', 'dg_in_text': '40'}
for fn, op in ops.items():
    pattern = rf'(let st = unsafe \{{ laser_{fn}\(.*\n    LaserError::from_status\(st\)\?;)'
    # Change the result of a real call in the test thread only. The adapter
    # must publish this substitute, even if it could compute the original.
    if fn == 'pt_counted':
        effect = 'out_ret = !out_ret;'
    elif fn == 'pt_lines':
        effect = 'out_ret += 1;'
    elif fn == 'dg_in_text':
        effect = 'result[2] += 1;'
    else:
        effect = 'dst[..bytes.len()].copy_from_slice(&bytes); out_ret = status | bytes.len() as u64;'
    insert = f"""
    super::CALLS.with(|bits| bits.set(bits.get() | (1u64 << {op})));
    if let Some((status,bytes)) = super::reply({op}) {{
        let _ = (&bytes,status);
        {effect}
    }}
    {"" if fn == "dg_in_text" else "if matches!(op,26|27|41) && out_ret <= dst.len() as u64 { super::remember(op, &dst[..out_ret as usize]); }"}"""
    text, n = re.subn(pattern, lambda m: m[0] + insert, text)
    assert n == 1, fn
dst.write_text(text + """
thread_local! { static REPLACED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
pub fn replaced() -> u64 { REPLACED.with(|bits| bits.get()) }
thread_local! { static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
thread_local! {
    static REPLIES: std::cell::RefCell<Vec<(u32,u64,Vec<u8>)>> = const { std::cell::RefCell::new(Vec::new()) };
}
thread_local! {
    static OUTPUTS: std::cell::RefCell<std::collections::BTreeMap<u32,Vec<u8>>> = Default::default();
}
fn remember(op:u32, data:&[u8]) {
    OUTPUTS.with(|m| m.borrow_mut().insert(op, data.to_vec()));
}
pub fn matches_output(op:u32, data:&[u8])->bool {
    OUTPUTS.with(|m| m.borrow().get(&op).map(Vec::as_slice)==Some(data))
}
pub fn substitute(op:u32, status:u64, bytes:&[u8]) {
    REPLIES.with(|queue| queue.borrow_mut().push((op,status,bytes.to_vec())));
}
fn reply(op:u32) -> Option<(u64,Vec<u8>)> {
    REPLIES.with(|queue| {
        let mut q = queue.borrow_mut();
        let index = q.iter().position(|item| item.0 == op)?;
        let (_,status,bytes) = q.remove(index);
        REPLACED.with(|bits| bits.set(bits.get() | (1u64 << op)));
        Some((status,bytes))
    })
}
pub fn check_replies() { REPLIES.with(|queue| assert!(queue.borrow().is_empty(), "K response was never requested")); }
pub fn take_calls() -> u64 { CALLS.with(|bits| bits.replace(0)) }
""")
