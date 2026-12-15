"""Log the two private revisions without changing the original pose operations."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys

out = Path(sys.argv[1]).resolve()
work = out/'propagation'
work.mkdir()
game = Path(os.environ['RUST_TREE'])/'game'
os.environ['CARGO_PKG_NAME'] = 'exact-game-core'
src = work/'src'
shutil.copytree(game/'core/src', src)
for unit, target, action, kind, sample in [
    ('world', 'self', 'self.posed = read;', 0, 'read'),
    ('sim', 'sim.world', 'sim.world.posed = sim.world.store.revision();', 1, 'sim.world.posed'),
    ('checkpoints', 'self.world', 'self.world.posed = self.world.store.revision();', 2, 'self.world.posed'),
]:
    path = src/f'{unit}.rs'
    original = path.read_text()
    assert original.count(action) == 1
    logged = f'''let before = {target}.posed;
        {action}
        eprintln!("GC_CURSOR {kind} {{}} {{}} {{}} {{}}", before.0, {sample}.0,
                  {target}.store.revision().0, {target}.posed.0);'''
    path.write_text(original.replace(action, logged))

deps = {'exact_game_'+n for n in ('data', 'derive', 'math', 'store', 'durable')}
libs = {}
dirs = set()
for line in (out/'order/libs.jsonl').read_text().splitlines():
    item = json.loads(line)
    if item.get('reason') != 'compiler-artifact':
        continue
    name = item['target']['name']
    for filename in item['filenames']:
        path = Path(filename)
        dirs.add(path.parent)
        if name in deps and path.suffix in ('.rlib', '.so', '.dylib'):
            libs[name] = path
assert libs.keys() == deps
flags = ['rustc', '--edition', '2021', *[f'-Ldependency={d}' for d in sorted(dirs)]]
flags += [f'--extern={n}={lib}' for n, lib in sorted(libs.items())]
observer = Path(__file__).with_name('observe.rs')
shutil.copy(observer, work/'observe.rs')
(work/'run.rs').write_text('mod observe; fn main() { observe::observe(); }\n')
def run(lib, name):
    binary = work/name
    subprocess.run([*flags, '--extern', f'exact_game_core={lib}', work/'run.rs', '-o', binary],
                   cwd=game, check=True)
    with (work/f'{name}.log').open('w') as stream:
        subprocess.run([binary], stderr=stream, cwd=work, check=True)

run(Path(os.environ['CARGO_TARGET_DIR'])/'debug/libexact_game_core.rlib', 'original')
lib = work/'libexact_game_core.rlib'
subprocess.run([*flags, '--crate-name', 'exact_game_core', '--crate-type', 'rlib',
                src/'lib.rs', '-o', lib], cwd=game, check=True)
run(lib, 'logged')
rows = [line.removeprefix('GC_CURSOR ') for line in (work/'logged.log').read_text().splitlines()
        if line.startswith('GC_CURSOR ')]
assert rows
(work/'observed.txt').write_text('\n'.join(rows)+'\n')
