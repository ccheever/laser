"""Swap only the covered bodies in a scratch copy. No changes to tests."""
from pathlib import Path
import os
import re
import shutil
import sys

out = Path(sys.argv[1])
# The standalone Delivery adapter reuses chance and LZ from libgc.a.
# Only the root check supplies World and Resources in libjoined.a.
assert sys.argv[2:] in ([], ['--joined'])
joined = sys.argv[2:] == ['--joined']
root = out / 'integrated'
here = Path(__file__).resolve().parent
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
    #[link(name = "ARCHIVE", kind = "static")]
    extern "C" {}
    include!(env!("GC_ABI"));
}
'''.replace('ARCHIVE', 'joined' if joined else 'gc'))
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
if joined:
    for method, body in {
        'tick': 'Tick(crate::gc::gc_world_tick(self.tick).unwrap().value)',
        'hz': 'crate::gc::gc_world_hz(self.schema.registration.hz).unwrap()',
        'dt': 'crate::gc::gc_world_dt(self.schema.registration.hz).unwrap()',
    }.items():
        pos = s.index('{', s.index('    pub fn ' + method + '(&self)')) + 1
        end = s.index('\n    }', pos)
        s = s[:pos] + '\n        ' + body + s[end:]
    p.write_text(s)
    # The schema still selects sealed and paged entries. Ordinary encoded
    # resources use K for the complete length-prefixed SipHash.
    p = src / 'resources.rs'
    s = p.read_text()
    old = 'let mut hash = Hasher::new();\n        hash.bytes(scratch.as_bytes());'
    assert s.count(old) == 1 and s.count('hash.finish()') == 2
    s = s.replace(old, 'let digest = crate::gc::gc_resource_digest(scratch.as_bytes()).unwrap();')
    s = s.replace('hash.finish()', 'digest').replace('use crate::data::{Hasher, Writer};', 'use crate::data::Writer;')
    p.write_text(s)
    # Preserve the trait, histories, diagnostic formatting and panic text.
    # K decides admission, epochs, cleanup, comparison and diagnostic keys.
    p = src / 'scratch.rs'
    s = p.read_text()
    start = s.index('struct Slot {')
    end = s.index('#[cfg(debug_assertions)]\nmod proof {')
    s = s[:start] + (here / 'scratch.rs').read_text() + '\n' + s[end:]
    start = s.index('                if kept != loaded || kept != opened {')
    end = s.index('\n            }\n            Ok(())', start)
    s = s[:start] + (here / 'proof.rs').read_text().rstrip() + s[end:]
    p.write_text(s)
for file in (root / 'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference / file.relative_to(root)).read_bytes()
