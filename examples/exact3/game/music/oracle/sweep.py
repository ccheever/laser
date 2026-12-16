"""Run after check.sh. Replay the complete original captures for each fault."""
import os, shutil, subprocess, sys
from pathlib import Path
from shlex import quote

os.environ.setdefault('HOST_CLANG', shutil.which('clang') or 'clang')
out = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'music-run'
files = sys.argv[1:] or sorted(str(p.with_suffix('')) for p in [*Path('.').glob('*.lsrk'), *Path('vendor/math').glob('*.lsrk')] if not p.stem.endswith('_tests'))
status = 0
for name in files:
    module = Path(name + '.lsrk')
    folder = out / 'sweep' / name
    folder.mkdir(parents=True, exist_ok=True)
    replay = (out / 'replay.lsrk').read_text()
    source = module.read_text()
    assert replay.count(source) == 1, 'Run check.sh again with this source'
    before, after = replay.split(source)
    (folder / 'before').write_text(before)
    (folder / 'after').write_text(after)
    cmd = ('export PATH="$PWD/oracle:$PATH"; '
           f'cat {quote(str(folder / "before"))} {quote(str(module))} {quote(str(folder / "after"))} '
           'oracle/boundaries.lsrk >probe.lsrk && '
           '"$LASER" test probe.lsrk --target=native64 >probe.log 2>&1')
    fast = ('export PATH="$PWD/oracle:$PATH"; '
            'cat types.lsrk tick.lsrk exm1.lsrk stream.lsrk schedule.lsrk track.lsrk layers.lsrk session.lsrk '
            'vendor/math/types.lsrk vendor/math/turn.lsrk owned.lsrk oracle/boundaries.lsrk >bounds.lsrk && '
            '"$LASER" test bounds.lsrk --target=native64 >bounds.log 2>&1')
    result = subprocess.run(['kmutate',module,'--root','.', '--max','40','--jobs','2','--fast',fast,'--seed',os.environ.get('MUTATION_SEED','2'),
                             '--run',cmd,'--out',folder / 'result.tsv'])
    status |= result.returncode
sys.exit(status)
