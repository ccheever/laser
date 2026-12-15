"""Preserve original callbacks and assertions. Capture their live column rows."""
import os
from pathlib import Path

src = Path(os.environ['RUST_TREE']) / 'game/core/tests/lending.rs'
s = src.read_text()
assert s.count('#[test]') == 3 and s.count('    run(|w| {') == 3
s = s.replace('fn run(f:', 'fn run(op: u32, f:')
s = s.replace('.edit(f);', '.edit(|w| capture(w, op, f));')
for op in range(3):
    s = s.replace('    run(|w| {', '    run(' + str(op) + ', |w| {', 1)
Path('lending.rs').write_text(s + '\n' + Path(__file__).with_name('lending.rs').read_text())
