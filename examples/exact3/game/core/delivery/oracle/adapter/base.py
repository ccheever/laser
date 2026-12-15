"""Swap only the base bodies in a scratch copy. No changes to tests."""
from pathlib import Path
import os
import re
import shutil
import sys

out = Path(sys.argv[1])
root = out / 'integrated'
here = Path(__file__).resolve().parents[3] / "oracle/adapter"
reference = Path(os.environ["RUST_TREE"])
shutil.copytree(reference, root, symlinks=True)
src = root / 'game/core/src'
shutil.copyfile(here / 'chance.rs', src / 'chance.rs')
shutil.copyfile(here / 'lz.rs', src / 'save/lz.rs')
mix, = re.findall(r'const GC_CHANCE_ID: u64=(\w+)', (out / 'gc.lsrk').read_text())
with (src / 'chance.rs').open('a') as f:
    f.write(f'\npub const CHANCE_ID: u64 = {mix};\n')
with (src / 'lib.rs').open('a') as f:
    f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    #[link(name = "gc", kind = "static")]
    extern "C" {}
    include!(env!("GC_ABI"));
}
''')
p = src / 'world.rs'
s = p.read_text()
for method in ['roll', 'roll_n', 'roll_at', 'roll_n_at']:
    pos = s.index('{', s.index('pub fn ' + method + '(')) + 1
    end = s.index('\n    }', pos)
    explicit, numbered = method.endswith('_at'), '_n' in method
    at, index = ('at.0' if explicit else '0'), ('i' if numbered else '0')
    fault = 'self.store.work().fault(Fault::RollAtWorldTick)' if explicit else 'false'
    s = (s[:pos] + f'\n        chance::draw(self.seed, self.tick, {at}, key.words(), {index}, '
         f'{str(explicit).lower()}, {str(numbered).lower()}, {fault}, purpose)' + s[end:])
p.write_text(s)
for file in (root / 'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference / file.relative_to(root)).read_bytes()
