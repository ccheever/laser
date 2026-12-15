"""Make an isolated copy of the reference. Never edit the supplied tree."""
from pathlib import Path
import os
import re
import shutil
import sys

work = Path(os.environ['work'])
dest = work / sys.argv[1]
# Cargo tracks source mtimes. Preserve them for exactly matching generated
# inputs across reruns to avoid relinking the entire contract compiler.
generated = ('Cargo.toml', 'Cargo.lock', 'port-math-oracle/Cargo.toml',
             'port-math-oracle/lib.rs', 'vector/Cargo.toml', 'svg-parse/Cargo.toml',
             'vector/src/record.rs', 'svg-parse/src/path.rs', 'svg-parse/src/transform.rs')
previous = {}
if sys.argv[1] == 'reference':
    for rel in generated:
        path = dest / rel
        if path.is_file():
            previous[path] = path.read_bytes(), path.stat().st_mtime_ns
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

for path, (data, mtime) in previous.items():
    if path.is_file() and path.read_bytes() == data:
        os.utime(path, ns=(path.stat().st_atime_ns, mtime))
