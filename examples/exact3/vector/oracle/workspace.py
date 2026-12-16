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
# Avoid rewriting the entire workspace on repeat runs on a shared disk.
# Prune stale files and links first, including previous overlay artifacts.
# Only these trees are edited by the math substitution and adapter.
# Keep them private. Dependencies stay at their pinned paths through
# directory links, with Cargo locked and all builds outside the tree.
private = {Path(__file__).resolve().parents[1].name}
if sys.argv[1] == 'reference':
    private.add('svg-parse')

def mirror(src, dst):
    dst.mkdir(exist_ok=True)
    inputs = {p.name: p for p in src.iterdir() if p.name not in ('.git', 'target')}
    for old in dst.iterdir():
        new = inputs.get(old.name)
        if old.is_symlink():
            old.unlink()
        elif old.is_dir():
            if new is None or new.is_symlink() or not new.is_dir():
                shutil.rmtree(old)
        elif (new is None or new.is_symlink() or not new.is_file()
              or not old.is_file() or old.stat().st_nlink != 1):
            old.unlink()
    for name, source in inputs.items():
        target = dst / name
        if dst == dest and source.is_dir() and name not in private:
            if target.is_dir():
                shutil.rmtree(target)
            target.symlink_to(source, target_is_directory=True)
        elif source.is_symlink():
            target.symlink_to(os.readlink(source))
        elif source.is_dir():
            mirror(source, target)
        else:
            if target.exists():
                a, b = source.stat(), target.stat()
                if (a.st_size == b.st_size and a.st_mode == b.st_mode
                        and a.st_mtime_ns == b.st_mtime_ns
                        and source.read_bytes() == target.read_bytes()):
                    continue
                target.unlink()
            shutil.copy2(source, target)

if dest.is_symlink():
    dest.unlink()
mirror(Path(os.environ['RUST_TREE']), dest)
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
