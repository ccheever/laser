"""Instrument a scratch copy of compiler bindings, immediately after each FFI call."""
from pathlib import Path
import re
import sys

src, dst = map(Path, sys.argv[1:])
text = src.read_text()
ops = ({'dg_run': 'op', 'dg_compile': 'op', 'dg_in_text': '40'} if 'pub fn dg_run(' in text
       else {'pt_run': 'op', 'pt_counted': '5', 'pt_lines': '6'})
for fn, op in ops.items():
    pattern = rf'(let st = unsafe \{{ laser_{fn}\(.*\n    LaserError::from_status\(st\)\?;)'
    text, n = re.subn(pattern, rf'\1\n    super::CALLS.with(|bits| bits.set(bits.get() | (1u64 << {op})));', text)
    assert n == 1, fn
dst.write_text(text + """
thread_local! { static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
pub fn take_calls() -> u64 { CALLS.with(|bits| bits.replace(0)) }
""")
