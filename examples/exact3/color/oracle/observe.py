"""Prepare an instrumented copy without changing either integration suite."""
from pathlib import Path
import os
import re
import shutil

d = Path(os.environ["COLOR_BUILD"])
src = d/"integrated/color/src"
dst = d/"observer"
dst.mkdir(exist_ok=True)
for name in ("surface.rs", "tables.rs"):
    shutil.copy(src/name, dst)
shutil.copy(d/"native/private.rs", dst)
shutil.copy("oracle/observe.rs", dst)

# Observe successful FFI calls after the checked status, below the adapter.
binding = (src/"color.rs").read_text()
def observe(m):
    symbol = m[2]
    assert "unsafe { laser_"+symbol+"(" in m[1]
    return m[1] + f'\n    crate::record("{symbol}");'

binding = re.sub(r'(pub fn (color_\w+)\([^{}]*\{[^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;)', observe, binding)
(dst/"color.rs").write_text(binding)

# Enable just the two private numeric probes, normally built under cfg(test).
adapter = (src/"lib.rs").read_text()
entries = []
def seed(m):
    entries.append(m[2])
    return m[1] + f'\n    if let Some(v) = crate::early({len(entries)}) {{ return v; }}'

adapter = re.sub(r'^#\[cfg\(test\)\]\nfn (number|pq_nits)\(',r'pub fn \1(', adapter, flags=re.M)
adapter = re.sub(r'^( *pub fn (\w+)\([^\n]+\{)$',seed,adapter,flags=re.M)
assert len(entries) == len(re.findall(r'\bpub fn ',adapter))
(dst/"adapter.rs").write_text(adapter + f'\npub const ENTRIES: usize = {len(entries)};\n')
