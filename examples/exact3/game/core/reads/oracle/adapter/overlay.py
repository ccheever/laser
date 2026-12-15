"""Preserve Rust data layout, module declarations and doctests, replace all impls."""
from pathlib import Path
import os
import shutil

home = Path(__file__).resolve().parent
tree = Path(os.environ['RUST_TREE'])
root = Path('integrated')
if not root.exists():
    shutil.copytree(tree, root, symlinks=True)
path = Path('game/core/src/read.rs')
lines = (tree / path).read_text().splitlines(keepends=True)
parts = [(1,46), (65,88), (258,260), (265,282), (307,314), (346,356), (412,417)]
decls = ''.join(''.join(lines[start-1:end]) for start,end in parts)
assert 'fn ' not in ''.join(line for line in decls.splitlines() if not line.startswith('/'))
decls = decls.replace('use crate::{PresentFault, Tick};','use crate::Tick;')
decls = decls.replace('Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord','Clone, Copy, Eq')
(root/path).write_text(decls + '\n' + (home/'read.rs').read_text())
for file in (root/'game').rglob('*.rs'):
    assert file.relative_to(root) == path or file.read_bytes() == (tree/file.relative_to(root)).read_bytes()
