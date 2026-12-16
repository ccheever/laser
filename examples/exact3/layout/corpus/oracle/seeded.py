"""Reuse only the seeded fault results for the exact tested K and oracle inputs."""
import hashlib
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LOCK = ROOT / 'oracle/seeded.json'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(value):
    return sha(json.dumps(value, sort_keys=True, separators=(',', ':')).encode())


def dependencies(name):
    # The rendered translation unit below covers all K imports and injected
    # helpers. Also tie the record to the raw inputs, before join normalizes
    # imports, indentation and public visibility.
    folder = ROOT if name == 'frames' else ROOT / name
    oracle = folder / 'oracle'
    paths = [ROOT/'oracle/vectors.py']
    paths += list(oracle.glob('*.xz')) + list(oracle.glob('*.lsrk'))
    paths += list((ROOT/'vendor/base').glob('*.lsrk'))
    if name == 'frames':
        paths += [oracle/'owner.rs', oracle/'faults.py', ROOT/'shared.lsrk']
        paths += list((ROOT/'frames').glob('*.lsrk'))
        paths += list((ROOT/'vendor/layout').rglob('*.lsrk'))
    elif name == 'inline':
        # The dispatch test has a separate record. Only the original
        # replay families, jobs, seeds and frame comparisons are in this set.
        paths += [oracle/(s+'.py') for s in ('protocol','columns','challenge')]
        paths += [folder/p for p in (folder/'join.txt').read_text().splitlines()
                  if p and p != 'selector.lsrk']
    else:
        paths += list(oracle.glob('*.py')) + [folder/'join.txt']
        paths += [folder/p for p in (folder/'join.txt').read_text().splitlines()
                  if p and not p.startswith('#')]
        paths += [ROOT/'oracle/matrix.py', ROOT/'oracle/families.py']
    hashes = {str(p.relative_to(ROOT)):sha(p.read_bytes()) for p in sorted(set(paths))}
    # The compiler invocation, result validation and vector renderers are
    # independent of the scheduler that chooses cached or fresh trials.
    check = (ROOT/'oracle/check.py').read_text()
    hashes['oracle/check.py:executor'] = sha(check.split('def main():')[0].encode())
    if name == 'inline':
        driver = (oracle/'run.py').read_text()
        hashes['inline/oracle/run.py:replay'] = sha(driver[driver.index('def replay('):driver.index('def main():')].encode())
    return fingerprint(hashes)


def identity():
    return dict(compiler_pin=os.environ['K_PIN'], exact3_pin=os.environ['EXACT3_PIN'],
                compiler_sha256=sha(Path(os.environ['LASER']).read_bytes()))


def result_signature(report):
    mutations = report['mutations']
    assert mutations and all(case['failed'] > 0 for case in mutations.values())
    return fingerprint([mutations, report.get('differential', {}).get('sweep_mutations')])


def previous(name, program, faults=None):
    if not LOCK.is_file():
        return None
    data = json.loads(LOCK.read_text())
    record = data['groups'].get(name)
    if not record or data['toolchain'] != identity():
        return None
    if record['program'] != sha(program.encode()) or record['inputs'] != dependencies(name):
        return None
    file = (ROOT if name == 'frames' else ROOT/name)/'evidence.json'
    if not file.is_file():
        return None
    previous = json.loads(file.read_text())
    if any(previous.get(k) != data['toolchain'][k] for k in ('compiler_pin','exact3_pin')):
        return None
    proof = previous['rung2'] if name == 'frames' else previous
    if name == 'inline':
        proof = dict(proof, mutations={k:v for k,v in proof['mutations'].items() if not k.startswith('selector/')})
    if record['results'] != result_signature(proof):
        return None
    if faults is not None and {k:(v['was'],v['became']) for k,v in proof['mutations'].items()} != faults:
        return None
    verified[name] = proof
    print('Verified',name,len(proof['mutations']),'seeded refusals from',data['revision'][:10],flush=True)
    return proof

def frame_program(suites, owner):
    from faults import source
    units = {**suites, 'measurements': (ROOT/'oracle/measurements.lsrk').read_text()}
    return json.dumps([owner, [(k, source(k).split('owner LcMeasurements:')[0], v)
                               for k, v in sorted(units.items())]])


verified = {}

def selector_inputs():
    # kmutate's fallback replays the entire inline group from its committed
    # vectors. Hash that dependency set too, even if --fast caught every fault.
    base = ROOT/'inline'
    inputs = [ROOT/'shared.lsrk', ROOT/'shared/digests.lsrk',
              ROOT/'oracle/check.py', ROOT/'oracle/vectors.py',
              base/'check.sh', base/'join.txt', base/'oracle/mutations.sh']
    inputs.extend(base/p for p in (base/'join.txt').read_text().splitlines())
    inputs.extend(base/'oracle'/p for p in ('run.py', 'selector.py', 'columns.py', 'protocol.py'))
    for pattern in ('*.lsrk', '*.xz'):
        inputs.extend((base/'oracle').glob(pattern))
    return {str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in sorted(set(inputs))}


def selector_proof():
    base = ROOT/'inline/oracle'
    record = json.loads((base/'selector.json').read_text())
    assert record['toolchain'] == identity(), 'selector sweep compiler changed'
    files = selector_inputs()
    assert record['inputs'] == files, 'selector sweep inputs changed'
    rows = [line for line in (base/'mutation-sample.tsv').read_bytes().splitlines(keepends=True)
            if line.startswith(b'inline/selector.lsrk\t')]
    assert len(rows) == 5 and sha(b''.join(rows)) == record['samples']
    results = record['mutations']
    assert result_signature(record) == record['results']
    assert {k:v['failed'] for k,v in results.items()} == {
        'selector/dispatch':3, 'selector/paragraph pair':2, 'selector/browser pair':1}
    return results
