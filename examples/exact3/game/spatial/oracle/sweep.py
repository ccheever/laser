"""Run after check.sh. Use the full unmodified input for each selected test."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path
from shlex import quote

os.environ.setdefault('HOST_CLANG', shutil.which('clang') or 'clang')
out = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'spatial-run'
cases = {
    'pages': 'pages_check',
    'oracle/caller': 'caller_check',
    'capability': 'live_check',
    'axis': 'live_check',
    'contacts': 'live_check',
    'vendor/data/text': 'examples', 'vendor/data/digest': 'swarm_check',
    'vendor/math/types': 'swarm_check', 'vendor/math/turn': 'swarm_check',
    'examples': 'examples', 'points': 'examples', 'readings': 'examples',
    'digest': 'swarm_check', 'swarm': 'swarm_check', 'exact': 'exact_check',
    'front': 'front_check', 'graph_store': 'persistent', 'member_ops': 'run-sample',
    'runs': 'run-sample', 'laws': 'law_check', 'meter': 'meter_check',
    'policy': 'policy_check', 'rounds': 'rounds_check', 'table': 'table_check',
}
files = sys.argv[1:] or sorted(str(p.with_suffix('')) for p in [*Path('.').glob('*.lsrk'), *Path('vendor/math').glob('*.lsrk'), Path('vendor/data/text.lsrk'), Path('vendor/data/digest.lsrk')] if not p.stem.endswith('_tests'))
# base.py selects four functions and the shared record. Seed exactly the
# text that is joined, so edits to unused dependency code do not count.
status = 0
if not sys.argv[1:] or 'active' in files:
    dest = out / 'sweep' / 'active'
    dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as scratch:
        root = Path(scratch)
        for path in ['modules', *Path('modules').read_text().split(), 'laws.lsrk', 'roots.lsrk',
                     'oracle/clang', 'oracle/boundaries.lsrk']:
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, root / path)
        (root / 'active.lsrk').write_bytes(subprocess.check_output([sys.executable, 'oracle/base.py']))
        cmd = ('export PATH="$PWD/oracle:$PATH"; '
               'cat active.lsrk $(cat modules) laws.lsrk roots.lsrk oracle/boundaries.lsrk >probe.lsrk && '
               '"$LASER" test probe.lsrk --target=native64 >probe.log 2>&1')
        status |= subprocess.run(['kmutate', 'active.lsrk', '--root', '.', '--max', '40','--jobs','2','--fast',cmd,
                                 '--seed', os.environ.get('MUTATION_SEED', '2'),
                                 '--run', cmd, '--out', dest / 'result.tsv'], cwd=root).returncode
for name in files:
    if name == 'active':
        continue
    module = Path(name + '.lsrk')
    folder = out / 'sweep' / name
    folder.mkdir(parents=True, exist_ok=True)
    case = cases.get(name, 'sample')
    replay = (out / (case + '.lsrk')).read_text()
    source = module.read_text()
    assert replay.count(source) == 1, 'Run check.sh again with this source'
    before, after = replay.split(source)
    (folder / 'before').write_text(before)
    (folder / 'after').write_text(after)
    # Catch invalid list links before running a long traversal on them.
    cmd = ('export PATH="$PWD/oracle:$PATH"; '
           'python3 oracle/base.py >bounds.lsrk && cat $(cat modules) laws.lsrk roots.lsrk oracle/boundaries.lsrk >>bounds.lsrk && '
           '"$LASER" test bounds.lsrk --target=native64 >bounds.log 2>&1 && '
           f'cat {quote(str(folder / "before"))} {quote(str(module))} {quote(str(folder / "after"))} >probe.lsrk && '
           '"$LASER" test probe.lsrk --target=native64 >probe.log 2>&1')
    if name == 'query':
        cmd=cmd.replace('oracle/boundaries.lsrk >>bounds.lsrk', 'oracle/boundaries.lsrk oracle/live_test.lsrk >>bounds.lsrk')
    if name == 'oracle/caller':
        cmd=cmd.replace('test probe.lsrk', 'test probe.lsrk --pilot-fuel 40000000')
    fast,rest=cmd.split(' && cat '+quote(str(folder / "before")),1)
    cmd='export PATH="$PWD/oracle:$PATH"; cat '+quote(str(folder / "before"))+rest
    if name=='pages':
        fast=('export PATH="$PWD/oracle:$PATH"; python3 oracle/page_vectors.py >bounds.lsrk && '
              '"$LASER" test bounds.lsrk --target=native64 >bounds.log 2>&1')
    result = subprocess.run(['kmutate',module,'--root','.', '--max','40','--jobs','2','--fast',fast,'--seed',os.environ.get('MUTATION_SEED','2'),
                             '--run',cmd,'--out',folder / 'result.tsv'])
    status |= result.returncode
sys.exit(status)
