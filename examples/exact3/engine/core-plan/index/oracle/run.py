"""Use the lead's oracle and frozen schema without writing to the parent."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path.cwd()
GROUP = ROOT / 'index'
sys.path.insert(1, str(ROOT / 'oracle'))
import check as parent
from check import WORK, LASER, run, evidence
from trace import join
from sources import tests
from published import body, tree_template
from adapter.controls import probes
import integration
from host_faults import sample
from targeted import targeted
from contract import work_faults
from sources import body as portable
from combined import is_mutation, mutation_totals
import sweep


def identify():
    version = subprocess.check_output([LASER, '--version'], text=True).strip()
    assert 'git='+evidence['compiler'] in version, version
    evidence['laser'] = version
    base = Path(os.environ.get('CP_BASE_DIR', ROOT/'../../base'))
    latest = max((base/'snapshot').glob('[0-9][0-9][0-9]'))
    text = Path('vendor/base/text.lsrk').read_bytes()
    if text != (latest/'text.lsrk').read_bytes():
        raise ValueError('lead UTF-8 vendor differs from latest base')
    evidence['base'] = dict(snapshot=latest.name, text_sha256=hashlib.sha256(text).hexdigest())
    print('UTF-8 matches base', latest.name, flush=True)
    rows = list(csv.DictReader((GROUP/'coverage.csv').read_text().splitlines()))
    inventory = csv.DictReader(Path('inventory.tsv').read_text().splitlines(),delimiter='\t')
    reference = {r['rust_path']:r for r in inventory if '/src/lists/index/' in r['rust_path']}
    assert len(rows)==len(reference) and set(reference)=={r['rust_path'] for r in rows}
    for row in rows:
        path = row['rust_path']
        assert row['rust_lines']==reference[path]['rust_lines']
        assert len((parent.RUST/path).read_bytes().splitlines())==int(row['rust_lines'])
        assert all(Path(f).is_file() for f in row['k_paths'].split(';'))
    evidence['index_rows'] = len(rows)
    ledger = subprocess.run(['python3','-B','oracle/ledger.py'],text=True,capture_output=True)
    evidence['parent_ledger'] = dict(exit=ledger.returncode, diagnostic=ledger.stderr.splitlines()[-1:])
    print(evidence['parent_ledger'], flush=True)


def boundary_tests(with_reader=True):
    oracle = GROUP / 'oracle'
    frames, n = parent.suite((oracle/'boundary.tsv').read_text())
    if not with_reader:
        reader = parent.suite('')[0]
        assert frames.startswith(reader)
        frames = frames[len(reader):]
    return (oracle/'boundaries.lsrk').read_text() + frames, n


def differential():
    data = parent.harness()
    oracle = GROUP / 'oracle'
    run(2, 'rustc', '--edition=2024', '--cfg', 'test', '-Adead_code', oracle / 'charges.rs', '-o', 'charges')
    if run(2, './charges') != (oracle / 'charges.tsv').read_text():
        raise ValueError('constructor or max_offset vectors changed')
    run(2, 'rustc', '--edition=2024', '--cfg', 'test', '-Adead_code', oracle / 'boundary.rs', '-o', 'boundary')
    if run(2, './boundary') != (oracle/'boundary.tsv').read_text():
        raise ValueError('measurement edges changed')
    lead = join()
    for name,(old,new) in parent.EDITS.items():
        if lead.count(old)!=1:
            raise ValueError('lead seed is ambiguous: '+name)
    suite, counts = tests()
    extra, counts['extra_operations'] = boundary_tests(with_reader=False)
    suite += extra + (oracle/"geometry_test.lsrk").read_text()
    suite += (oracle/'sum_tree_test.lsrk').read_text()
    suite += (oracle/'ties_test.lsrk').read_text()
    suite += (oracle/'debug_test.lsrk').read_text()
    suite += (oracle/'leases_test.lsrk').read_text()
    suite += (oracle/'work_test.lsrk').read_text()
    counts['traces'] = len({s.split('\t')[1] for s in data.splitlines() if s.startswith('trace\t')})
    n = len(re.findall(r'^pub fn test_', suite, re.M))
    for narrow, file in [(False,'native.lsrk'), (True,'wasm.lsrk')]:
        (WORK/file).write_text(body(narrow)+suite)
        run(1, LASER, 'verify', file, '--lean')
        if narrow:
            run(1, LASER, 'build', file, '--release', '--lean', '--target=wasm32', '-o', 'test.wasm')
            run(2, 'node', ROOT/'oracle/wasm.js', 'test.wasm', '--suite', file, n, counts=counts)
        else:
            run(2, LASER, 'test', file, counts=counts)
        assert evidence['rungs']['2'][-1]['passed']==n
    # Exercise the exact lead join too, including its private reservation.
    source = join()+parent.suite(data)[0]+Path('oracle/private.lsrk').read_text()
    (WORK/'lead.lsrk').write_text(source)
    run(1, LASER, 'verify', 'lead.lsrk', '--lean')
    run(2, LASER, 'test', 'lead.lsrk')
    integration.build()
    probes()


def mutations():
    path = GROUP / 'oracle/faults.json'
    if not path.exists() or json.loads(path.read_text())['sha256']!=sweep.digest():
        sweep.run()
    report = json.loads(path.read_text())
    assert report['sha256']==sweep.digest()
    seeds = report['seeds']
    assert set(seeds)==set(sweep.EDITS)|set(sweep.EXTRA)
    assert all(v=='refused' for v in seeds.values()), [k for k,v in seeds.items() if v!='refused']
    with (GROUP/'mutation-survivors.tsv').open() as f:
        reasons = {(r['file'],r['line'],r['was'],r['became']):r['reason']
                   for r in csv.DictReader(f, delimiter='\t')}
    rows = report['kmutate']
    assert {r['file'] for r in rows} == {p.name for p in GROUP.glob('*.lsrk')}
    # The fixed sweep is cached only for its original vector set. Rerun
    # regressions that distinguish its survivors on every check.
    extra, _ = boundary_tests()
    candidate = body(True)
    assert sweep.replay(candidate+extra)=='accepted'
    followups = {
        'past_last': ('if i>=s.length: return 0\n\tvar row=cp_index_leaf', 'if i>s.length: return 0\n\tvar row=cp_index_leaf'),
        'epoch_noise': ('if row.measured!=epoch: return false', 'if false: return false'),
        'compaction': ('not cp_index_copy_key(bytes:, edit dst: scratch, row:)', 'true'),
        'splice_capacity': ('s.entries+=as_u64(start)\n\t\t\t\t\treturn 6', 'return 6'),
        'partial_nodes': ('while nodes.len>first: nodes.pop()', 'while nodes.len<first: nodes.pop()'),
    }
    for name,(old,new) in followups.items():
        assert candidate.count(old)==1 and sweep.replay(candidate.replace(old,new)+extra,name)=='refused', name
    # Three followups retest the same edits as kmutate. Count them
    # once, under their original file. Only the other two are new.
    additional = set(followups)
    refused = 0
    for row in rows:
        regression = {
            ('storage.lsrk','297'): ('compaction', *followups['compaction']),
            ('updates.lsrk','20'): ('past_last','>=','>'),
            ('updates.lsrk','68'): ('epoch_noise','row.measured!=epoch','false')
        }.get((row['file'],row['line']))
        if row['result']=='refused':
            refused+=1
        elif (regression and row['result'].lower()=='survived'
              and (row['was'],row['became']) == regression[1:]):
            additional.remove(regression[0])
            refused+=1
        else:
            key = tuple(row[f] for f in ('file','line','was','became'))
            if row['result'].lower()!='survived' or not reasons.pop(key,None):
                raise ValueError(row)
    assert not reasons
    targeted('ties')
    targeted('debug')
    targeted('leases')
    sample('geometry',portable(True)+'// FRAGMENT\n')
    sample('sum_tree',tree_template(True))
    work_faults()
    results = evidence['rungs']['2']
    results.append(dict(command='Wasm boundary regressions', mutation='budget faults',
                        cases=sorted(additional), retests=sorted(set(followups)-additional),
                        tried=len(additional), refused=len(additional)))
    results.append(dict(command=report['command'], sha256=report['sha256'],
                        mutation='named K edits', tried=len(seeds), refused=len(seeds)))
    results.append(dict(command=report['command'], sha256=report['sha256'],
                        mutation='kmutate with regressions', tried=len(rows),
                        refused=refused, equivalent=len(rows)-refused))
    evidence['fault_totals'] = mutation_totals([r for r in results if is_mutation(r)])


def main():
    identify()
    differential()
    if sys.argv[1:] == ['replay']:
        evidence['scope'] = 'replay only, no mutations or integration'
        return
    mutations()
    integration.compare()


if __name__ == '__main__':
    if sys.argv[1:] == ['bench']:
        from bench import measure
        measure()
        shutil.rmtree(WORK)
        sys.exit(0)
    if sys.argv[1:] not in ([], ['replay']):
        sys.exit('usage: ./check.sh [bench|replay]')
    try:
        main()
    except Exception as error:
        evidence['failure'] = str(error)
        print('Build retained at', WORK)
        raise
    else:
        shutil.rmtree(WORK)
    finally:
        name = 'replay-evidence.json' if sys.argv[1:] else 'evidence.json'
        (GROUP/name).write_text(json.dumps(evidence, indent=2) + '\n')
