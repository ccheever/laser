"""Rebuild just the closed Scene and its immutable Rust observations."""
import os
from pathlib import Path
import subprocess
import tempfile

root = Path(os.environ['HISTORY_CORE'])
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
    src = ''.join((root / name).read_text() + '\n' for name in
                  (root / 'base/join').read_text().splitlines() if name)
    src += Path('physics.lsrk').read_text()
    cases = [line.split() for line in Path('oracle/vectors.txt').read_text().splitlines()
             if line.startswith('physics ')]
    assert cases
    for i, (_, ticks, expected) in enumerate(cases):
        src += f'pub fn test_gc_physics_{i}() -> bool:\n\treturn gc_physics_baseline({ticks})=={expected}\n'
    Path(temp, 'scene.lsrk').write_text(src)
    subprocess.run([os.environ['LASER'], 'test', 'scene.lsrk'], check=True, cwd=temp)
