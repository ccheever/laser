"""Replay each refused kmutate survivor of the shared API. Require a real
client test failure.

shared/regressions.json holds [module, line number, line, mutated line]. For
each, the module is regenerated from its edited API with vendor.py and
the module's own client test must report a failing test_gds_ case. A
compiler rejection earns no credit. S holds the joined crate (gd.lsrk).
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json, os, shutil, subprocess, sys, tempfile

here = Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(here))
from vendor import module

d = Path(os.environ['S'])
crate = (d / 'gd.lsrk').read_text()
cases = json.loads((here / 'regressions.json').read_text())
for name, n, before, after in cases:
    assert (here / 'api' / f'{name}.lsrk').read_text().split('\n')[n - 1] == before, (name, n, before)


def check(case):
    name, n, before, after = case
    lines = (here / 'api' / f'{name}.lsrk').read_text().split('\n')
    lines[n - 1] = after
    api = '\n'.join(lines)
    with tempfile.TemporaryDirectory(dir=d) as tmp:
        tmp = Path(tmp)
        for f in here.glob('*.lsrk'):
            shutil.copy(f, tmp / f.name)
        (tmp / f'{name}.lsrk').write_text(module(api, crate))
        p = subprocess.run([os.environ['LASER'], 'test', f'{name}_test.lsrk', '--target=native64'],
                           capture_output=True, text=True, cwd=tmp)
        msg = p.stdout + p.stderr
        ok = p.returncode != 0 and 'FAIL test_gds_' in msg
        word = 'refused' if ok else 'SURVIVED'
        return ok, f'{word} {name}:{n} {after.strip()!r}' + ('' if ok else '\n' + msg[-600:])


with ThreadPoolExecutor(max_workers=2) as pool:
    results = list(pool.map(check, cases))
for ok, line in results:
    print(line, flush=True)
refused = sum(ok for ok, _ in results)
print(f'shared mutants refused: {refused}/{len(cases)}')
sys.exit(0 if refused == len(cases) else 1)
