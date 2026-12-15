"""Replay every launch_set observation in K and refuse seeded mutations.

The stock launch_set tests pass first. The capture then reruns them with
each Set::derive and each seeded Unindexed derive_by recorded, plus one
lead case for edges the stock tests do not reach (see seeds.py). K decodes
each plan Rust encoded, derives its set and must match the eight counters
and the Debug text of (rows, refused) on the three arms.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(root/'codec/oracle'))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from source import source
from suite import build

env = os.environ
src = root/'launch'
work = Path(tempfile.mkdtemp(prefix='plan_launch_', dir=env['TMPDIR']))
print(work, flush=True)
laser = env['LASER']
rust = Path(env['RUST_TREE'])
binary = Path(shutil.which(laser))
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
evidence = dict(host=platform.platform(), rungs={'1': [], '2': []}, files={},
                compiler_pin=env['K_PIN'], compiler_sha256=sha(binary),
                rustc=env['PLAN_TOOLCHAIN'], exact3_pin=env['EXACT3_PIN'])

# The public launch names, as README maps them from src/launch_set.rs.
PUBLIC = ('plan_launch_set_derive', 'plan_launch_set_derive_by', 'plan_is_readonly_graphql_document',
          'plan_reads_source', 'plan_reads_headers', 'plan_reads_token', 'plan_lookup_source',
          'plan_lookup_token', 'plan_index_new', 'plan_launch_debug')

EXPECTED_TESTS = 152
EXPECTED_COUNTS = {'launch': 144, 'seeded': 6, 'readonly': 8}
PINNED = {'tests': 21, 'counts': {'launch': 144, 'tests_with_calls': 21, 'readonly': 8},
          'sha256': 'd5c48531ffb21ba317276d2044a3adf0a1fff5be5320b5c1f140d1c6da9d575c'}

# Each seeded edit must fail at least one replayed case on some arm.
MUTATIONS = [
    ('_steps', 'if spent.steps>1024:', 'if spent.steps>1025:'),
    ('_nodes', 'if spent.nodes>256:', 'if spent.nodes>257:'),
    ('_bytes', 'if spent.bytes>4096:', 'if spent.bytes>4097:'),
    ('_mutation', 'if name.len==8 and name.eq_at(0,b"mutation"): return false', 'if false: return false'),
    ('_escape', 'doc[i]==92 and doc[i+1]==34 and doc[i+2]==34 and doc[i+3]==34',
     'doc[i]==93 and doc[i+1]==34 and doc[i+2]==34 and doc[i+3]==34'),
    ('_sources', '\tvisits.sources+=1\n', '\tvisits.sources+=0\n'),
    ('_headers', 'visits.headers+=f.headers.len', 'visits.headers+=0'),
    ('_tokens', 'visits.tokens+=1', 'visits.tokens+=0'),
    ('_first', 'if store.at(start+pos)==0: store[start+pos]=i+1', 'store[start+pos]=i+1'),
    ('_shared', 'else if asks.at(r.source.index)>1:', 'else if asks.at(r.source.index)>2:'),
    ('_rows', 'if rows.len==PLAN_LAUNCH_ROWS or over.len>0:', 'if rows.len==PLAN_LAUNCH_ROWS+1 or over.len>0:'),
    ('_accept', 'lower: b"accept"): seen=seen|1', 'lower: b"accepts"): seen=seen|1'),
    ('_if', 'a: w.cond, b: w.yes, c: v)', 'a: w.cond, b: v, c: w.yes)'),
    ('_scan', 'if (seeds&PLAN_LAUNCH_SCAN_SOURCES)!=0:', 'if false:'),
    ('_theme', 'if (seeds&PLAN_LAUNCH_SCAN_THEME)==0:', 'if true:'),
    ('_early', 'if found!=PLAN_NONE and (seeds&PLAN_LAUNCH_EARLY_HEADERS)!=0:', 'if false:'),
]


def run(*cmd, cwd=work, rung=2, negative=False):
    label = shlex.join(list(map(str, cmd)))
    for folder, key in [(work, 'WORK'), (root, 'PLAN_SRC'), (laser, 'LASER')]:
        label = label.replace(str(folder), '$'+key)
    print(label, flush=True)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    row = dict(command=label, cwd=str(cwd).replace(str(work), '$WORK').replace(str(rust), '$RUST_TREE'),
               exit=p.returncode)
    evidence['rungs'][str(rung)].append(row)
    if bool(p.returncode) != negative:
        (work/'failure.log').write_text(p.stdout)
        raise RuntimeError(p.stdout[-1800:])
    if '--json' in cmd:
        info = json.loads(p.stdout)
        if 'arms' in info:
            assert set(info['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
            assert bool(info['failed']) == negative and (negative or info['passed'] > 0)
            assert info['fuel_exhausted'] == 0
            row.update({k: info[k] for k in ['passed', 'failed', 'arms', 'pilot_fuel', 'fuel_exhausted']})
        else:
            assert info['lean_certify_ok'] and info['verification_mode'] == 'lean4'
            row.update(approved=info['lean_approved_sites'], sites=info['lean_total_sites'],
                       residual=len(info['lean_residuals']))
    return p.stdout


def lean():
    """Lean certifies the production launch code the public names reach."""
    entry = '// '+' '.join(PUBLIC)+'\n'
    body = source(entry)
    for name in PUBLIC:
        assert re.search(rf'(?m)^(pub )?fn {name}\(', body), name
    (work/'api.lsrk').write_text(body)
    run(laser, 'verify', 'api.lsrk', '--target=native64', '--lean', '--json', rung=1)


def fixtures():
    output = run('cargo', 'test', '--offline', '--locked', '--release', '-p', 'exact-plan',
                 '--test', 'launch_set', cwd=rust)
    passed = [int(n) for n in re.findall(r'test result: ok\. (\d+) passed', output)]
    assert passed == [20], passed
    evidence['rungs']['2'][-1]['passed'] = sum(passed)
    run('python3', root/'oracle/format_inputs.py', 'launch')
    inputs = work/'format-inputs'
    report = json.loads((inputs/'report.json').read_text())
    assert report == {'launch_set': PINNED}, report
    body, ledger, counts = build(inputs)
    assert counts == EXPECTED_COUNTS, counts
    assert len(ledger) == 21 and all(sum(seen.values()) > 0 for seen in ledger.values()), ledger
    evidence['fixtures'] = dict(counts=counts, ledger=ledger)
    for suffix, before, after in [('', None, None), *MUTATIONS]:
        file = 'launch'+suffix+'.lsrk'
        if suffix:
            assert body.count(before) == 1, before
        (work/file).write_text(body.replace(before, after) if suffix else body)
        run(laser, 'test', file, '--target=native64', '--pilot-fuel', '200000000', '--json',
            negative=bool(suffix))
        row = evidence['rungs']['2'][-1]
        if suffix:
            row['mutation'] = [before, after]
        else:
            assert row['passed'] == EXPECTED_TESTS, row
    evidence['files']['plan/src/launch_set.rs'] = 2
    evidence['files']['plan/tests/launch_set.rs'] = 2


lean()
fixtures()
assert evidence['compiler_sha256'] == sha(binary)
assert evidence['compiler_pin'] == (Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok'] = True
(src/'evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
print('launch check passed', flush=True)
