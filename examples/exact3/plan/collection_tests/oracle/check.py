"""Replay every call the pinned collection tests make in K and refuse seeded edits.

The five test files (collection.rs with projected_order.rs,
served_extended.rs, collection_add_id.rs and collection_allocation.rs)
first pass unchanged under Cargo. harvest.py then reruns them with
capture.rs, which records each CollectionPlan encode and decode and each
ordinary Plan decode with Rust's result and Display text; 17 lead
encodes (lead::preflight) reach the preflight branches no test does. The release
build of the K replay (replay.lsrk, through probe.lsrk) must match every
record (drive.rs). One record of each op and outcome replays on the
three arms. Lean must certify the replay's reach, and the release build
must pass its certify gate.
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
here = Path(__file__).resolve().parent
sys.path.insert(0, str(root/'codec/oracle'))
sys.path.insert(0, str(here))
from source import source
import tests

env = os.environ
src = root/'collection_tests'
work = Path(tempfile.mkdtemp(prefix='plan_ctests_', dir=env['TMPDIR']))
print(work, flush=True)
laser = env['LASER']
rust = Path(env['RUST_TREE'])
binary = Path(shutil.which(laser))
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
evidence = dict(host=platform.platform(), rungs={'1': [], '2': []}, files={},
                compiler_pin=env['K_PIN'], compiler_sha256=sha(binary),
                rustc=env['PLAN_TOOLCHAIN'], exact3_pin=env['EXACT3_PIN'])

# Cargo's own result for each file: passed and ignored.
STOCK = {'collection': (58, 1), 'served_extended': (2, 0), 'collection_add_id': (2, 0),
         'collection_allocation': (2, 1)}
HARVEST = {'collection': (58, 919), 'served_extended': (2, 19), 'collection_add_id': (2, 15),
           'collection_allocation': (3, 3)}
EXPECTED = {'cases': 958, 'format': 169, 'links': 3, 'ok': 345, 'op10': 102, 'op7': 473,
            'op8': 383, 'refused': 441, 'tests': 65}
SUBSET = 49

MUTATIONS = [
    ('_count', 'if count!=1: return plan_collection_status(name: d.name, reason: PLAN_REFUSE_COUNT)',
     'if count>2: return plan_collection_status(name: d.name, reason: PLAN_REFUSE_COUNT)'),
    ('_entry', 'if header.snapshot_entry.len!=0: return plan_collection_format(plan_error(tag: PLAN_WRONG_ENTRY',
     'if false: return plan_collection_format(plan_error(tag: PLAN_WRONG_ENTRY'),
    ('_surface', 'if plan_collection_text(data: text, name: s, want: b"terminal"):', 'if false:'),
    ('_guard_byte', 'body[at]=PLAN_COLLECTION_EACH', 'body[at]=PLAN_COLLECTION_ORDINARY_EACH'),
    ('_name', 'if d.name.len==0 or d.name.len>PLAN_MAX_COUNT: return PLAN_REFUSE_NAME',
     'if d.name.len==0: return PLAN_REFUSE_NAME'),
    ('_entity_size', 'if texts.at(d.entities.start+i).len>PLAN_MAX_COUNT: return PLAN_REFUSE_TOO_LARGE', 'let _=0'),
    ('_entities', 'or d.entities.len>PLAN_ROW_FIELDS: return PLAN_REFUSE_TOO_LARGE', ': return PLAN_REFUSE_TOO_LARGE'),
    ('_pitch', 'if d.pitch==0 or d.pitch>=9218868437227405312: return PLAN_REFUSE_PITCH',
     'if d.pitch>=9218868437227405312: return PLAN_REFUSE_PITCH'),
    ('_pointers', 'if ptrs.len!=0 and not named: return PLAN_REFUSE_SOURCE', 'let _=named'),
    ('_validate', 'if e.tag==PLAN_CAPACITY: return plan_collection_room(which: 1, need: e.x, have: scratch.len)\n\tif e.tag!=PLAN_OK: return plan_collection_format(e)',
     'if e.tag==PLAN_CAPACITY: return plan_collection_room(which: 1, need: e.x, have: scratch.len)'),
    ('_checked', 'if checked.tag!=0: return checked', 'let _=checked'),
    ('_guard', 'if guard.tag!=0: return guard', 'let _=guard'),
    ('_fix_text', 'b"replace the whole collection plan"', 'b"replace the collection plan"'),
    ('_prefix', 'b: b"collection "): return false', 'b: b"collection: "): return false'),
    ('_nested', 'b: b"re-encode the declaration ("): return false', 'b: b"re-encode the declaration "): return false'),
    ('_links', 'b: b"regenerate its product links from the admitted plan")', 'b: b"regenerate its product links")'),
    ('_magic', 'if mode==PLAN_CODEC_SNAPSHOT and entry.len==0:', 'if mode==PLAN_CODEC_SNAPSHOT:'),
]
# Each entry returning without K's work must fail too (R9).
SKIPS = [
    ('plan_collection_plan_encode', 'return plan_collection_status(name: d.name, reason: 0)'),
    ('plan_collection_preflight', 'return plan_collection_status(name: d.name, reason: 0)'),
    ('plan_collection_check_decoded', 'return plan_collection_status(name: d.name, reason: 0)'),
    ('plan_collection_plan_decode_with', 'return plan_collection_status(name: plan_collection_empty_text(), reason: 0)'),
    ('plan_decode_admitted', 'return plan_error(tag: PLAN_OK, x: 0, y: 0)'),
    ('plan_collection_error_display', 'return true'),
]


def skip(name, ret):
    """An early return after the facets line of fn name."""
    def apply(body):
        assert body.count('fn '+name+'(') == 1, name
        at = body.index('fn '+name+'(')
        line = body.index('\n', body.index('\tfacets', at))+1
        return body[:line]+'\tif true: '+ret+'\n'+body[line:]
    return apply


def run(*cmd, cwd=work, rung=2, negative=False, capture=False):
    label = shlex.join(list(map(str, cmd)))
    for folder, key in [(work, 'WORK'), (root, 'PLAN_SRC'), (laser, 'LASER'), (rust, 'RUST_TREE')]:
        label = label.replace(str(folder), '$'+key)
    print(label, flush=True)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE if capture else subprocess.STDOUT, text=True)
    row = dict(command=label, exit=p.returncode)
    evidence['rungs'][str(rung)].append(row)
    if bool(p.returncode) != negative:
        (work/'failure.log').write_text(p.stdout+(p.stderr or ''))
        raise RuntimeError((p.stdout+(p.stderr or ''))[-1800:])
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


def stock():
    """The unchanged tests pass under Cargo, ignored ones included in the count."""
    args = [a for f in STOCK for a in ('--test', f)]
    out = run('cargo', 'test', '--offline', '--locked', '--release', '-p', 'exact-plan', *args,
              '--', '--show-output', cwd=rust)
    (work/'stock.log').write_text(out)
    found = {}
    for chunk in out.split('Running ')[1:]:
        name = re.match(r'tests/(\w+)\.rs', chunk)
        result = re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', chunk)
        if name and result:
            found[name.group(1)] = tuple(map(int, result.groups()))
    assert found == STOCK, found
    evidence['stock'] = found


def harvest():
    out = run('cargo', 'build', '--offline', '--locked', '--release', '-p', 'exact-plan',
              '--message-format=json', cwd=rust, capture=True)
    rlib, = [f for line in out.splitlines() if line.startswith('{')
             for msg in [json.loads(line)] if msg.get('reason') == 'compiler-artifact'
             and msg['target']['name'] == 'exact_plan' for f in msg['filenames'] if f.endswith('.rlib')]
    release = Path(env['CARGO_TARGET_DIR'])/'release'
    deps = sorted({str(f.parent) for f in release.rglob('*.rlib')})
    report = json.loads(run('python3', here/'harvest.py', work, rlib, *deps))
    for name, (count, records) in HARVEST.items():
        assert (report[name]['tests'], report[name]['records']) == (count, records), (name, report[name])
    ignored = report['collection_allocation']['ignored']
    # Upstream ignores it: the decode matches but Rust makes one body-sized allocation.
    assert ignored['exit'] != 0 and 'body-sized allocations' in ignored['output'], ignored
    evidence['harvest'] = report
    rows = tests.gather(work)
    counts = tests.stats(rows)
    assert counts == EXPECTED, counts
    evidence['records'] = dict(counts=counts, sha256=sha(work/'records.bin'))
    return rows


def drive(body, name, rung, lean):
    """Build the probe from body and replay every record natively."""
    (work/(name+'.lsrk')).write_text(body)
    if lean:
        run(laser, 'verify', name+'.lsrk', '--target=native64', '--lean', '--json', rung=1)
    run(laser, 'build', name+'.lsrk', '--target=native64', '--release', *(['--lean'] if lean else []),
        '--static-lib', 'lib'+name+'.a', '--emit-abi', name+'abi', rung=rung)
    env['CTEST_BINDINGS'] = str(work/(name+'abi')/(name+'.rs'))
    run(env['PLAN_RUSTC'], '--edition=2021', '-O', '-Cpanic=abort', here/'drive.rs', '-L.',
        '-lstatic='+name, '-o', 'drive_'+name, rung=rung)
    if lean:
        result = json.loads(run('./drive_'+name, 'records.bin', rung=rung))
    else:
        # A seeded edit may also trap; that refuses it too.
        p = subprocess.run(['./drive_'+name, 'records.bin'], cwd=work, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True)
        evidence['rungs'][str(rung)].append(dict(command='./drive_'+name+' records.bin', exit=p.returncode))
        print('./drive_'+name+' records.bin', flush=True)
        result = json.loads(p.stdout) if p.returncode == 0 else dict(cases=0, failed=['trap'])
    evidence['rungs'][str(rung)][-1].update(cases=result['cases'], unmatched=len(result['failed']))
    return result


def replay(rows):
    helpers = (root/'account/oracle/envelope.lsrk').read_text()+(here/'replay.lsrk').read_text()
    probe = source(helpers+(here/'probe.lsrk').read_text())
    subset, n = tests.build(rows)
    assert n == SUBSET, n
    result = drive(probe, 'ctprobe', 1, True)
    assert result['failed'] == [] and result['cases'] == EXPECTED['cases'], result
    (work/'ctests.lsrk').write_text(subset)
    run(laser, 'test', 'ctests.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json')
    assert evidence['rungs']['2'][-1]['passed'] == n
    evidence['three_arm'] = n
    edits = [(suffix, before, after, None) for suffix, before, after in MUTATIONS]
    edits += [('_skip_'+name.removeprefix('plan_'), None, None, skip(name, ret)) for name, ret in SKIPS]
    refused = []
    for suffix, before, after, apply in edits:
        if apply is None:
            assert probe.count(before) == 1 and subset.count(before) == 1, before
            apply = lambda body, b=before, a=after: body.replace(b, a)
        mutated = drive(apply(probe), 'ctprobe'+suffix, 2, False)
        evidence['rungs']['2'][-1]['mutation'] = suffix if before is None else [before, after]
        if mutated['failed']:
            refused.append(suffix)
            continue
        (work/('ctests'+suffix+'.lsrk')).write_text(apply(subset))
        run(laser, 'test', 'ctests'+suffix+'.lsrk', '--target=native64', '--pilot-fuel', '200000000',
            '--json', negative=True)
        evidence['rungs']['2'][-1]['mutation'] = suffix if before is None else [before, after]
        refused.append(suffix)
    assert len(refused) == len(edits)
    evidence['mutations_refused'] = len(refused)


stock()
replay(harvest())
for path in ('plan/tests/collection.rs', 'plan/tests/collection/projected_order.rs',
             'plan/tests/collection_add_id.rs', 'plan/tests/collection_allocation.rs',
             'plan/tests/served_extended.rs'):
    evidence['files'][path] = 2
assert evidence['compiler_sha256'] == sha(binary)
assert evidence['compiler_pin'] == (Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok'] = True
(src/'evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
print('collection_tests check passed', flush=True)
