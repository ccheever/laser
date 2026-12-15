"""Make an isolated copy of the reference. Never edit the supplied tree."""
from pathlib import Path
import os
import re
import shutil
import sys

work = Path(os.environ['work'])
dest = work / sys.argv[1]
if dest.exists():
    shutil.rmtree(dest)
shutil.copytree(os.environ['RUST_TREE'], dest, symlinks=True,
                ignore=shutil.ignore_patterns('.git', 'target'))
if sys.argv[1] == 'overlay':
    sys.exit(0)

# Only the math reference substitutes libm. Add the path dependency
# explicitly to the scratch lock, keeping every existing resolved version.
crate = sys.argv[2]
modules = (['canvas/src/geom.rs', 'canvas/src/path2d.rs', 'canvas/src/context.rs']
           if crate == 'canvas' else
           ['vector/src/record.rs', 'svg-parse/src/path.rs', 'svg-parse/src/transform.rs'])
shutil.copytree(Path(__file__).with_name('math'), dest / 'port-math-oracle')
manifest = dest / 'Cargo.toml'
manifest.write_text(manifest.read_text().replace('members = [', 'members = [\n    "port-math-oracle",', 1))
lock = dest / 'Cargo.lock'
text = lock.read_text()
assert 'name = "libm"\nversion = "0.2.16"' in text
for package in sorted({path.split('/')[0] for path in modules}):
    path = dest / package / 'Cargo.toml'
    path.write_text(path.read_text()+'\n[dependencies.port-math-oracle]\npath = "../port-math-oracle"\n')
    start = text.index('dependencies = [', text.index('name = "exact-' + package + '"\n'))
    end = text.index('\n]', start)
    text = text[:end]+'\n "port-math-oracle",'+text[end:]
lock.write_text(text+'\n[[package]]\nname = "port-math-oracle"\nversion = "0.1.0"\ndependencies = [\n "libm",\n]\n')
for rel in modules:
    path = dest / rel
    text, n = re.subn(r'\.(sin_cos|sin|cos|tan|hypot|atan2|acos|sqrt)\(', r'.port_\1(', path.read_text())
    assert n, rel
    path.write_text(text+'\n#[allow(unused_imports)]\nuse port_math_oracle::{Angles as _, Measured as _};\n')

# exact-color already calls libm directly. Check the reference actually
# has the pin and no platform methods slipped through in either module.
assert 'libm = "=0.2.16"' in (dest / 'color/Cargo.toml').read_text()
for name in ('lib', 'mix'):
    code = (dest / 'color/src' / (name + '.rs')).read_text()
    assert 'libm::' in code
    assert not re.search(r'\.(powf|sin_cos|sin|cos|tan|exp|ln|log|atan|atan2|cbrt|hypot|sqrt)\(', code), name
print('exact-color calls libm 0.2.16 directly')
