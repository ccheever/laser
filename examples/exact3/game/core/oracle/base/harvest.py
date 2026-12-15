"""Add recording calls only in a scratch copy. Rust tests stay byte-identical."""
import os
from pathlib import Path
import shutil
import sys

out = Path(sys.argv[1])
root = out / 'harvest'
trace = out / 'trace'
trace.mkdir()
shutil.copytree(Path(os.environ["LANE_ROOT"]) / "rust", root, symlinks=True)
src = root / 'game/core/src'
shutil.copyfile(Path(__file__).with_name('harvest.rs'), src / 'harvest.rs')
with (src / 'lib.rs').open('a') as f:
    f.write('\nmod harvest;\n')


def insert(path, name, statement):
    text = path.read_text()
    assert text.count('fn ' + name + '(') == 1
    pos = text.index('{', text.index('fn ' + name + '(')) + 1
    path.write_text(text[:pos] + '\n    crate::harvest::' + statement + ';' + text[pos:])


insert(src / 'chance.rs', 'roll', 'roll(seed, purpose, key, tick, i)')
insert(src / 'save/lz.rs', 'compress', "block(b'c', input)")
insert(src / 'save/lz.rs', 'decompress', "block(b'd', input)")
