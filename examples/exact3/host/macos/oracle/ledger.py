"""Audit the per-file ledger and measurement links. Never infer test credit."""
from pathlib import Path
from collections import Counter
import csv, json, sys, os
from faults import missing_returns
from vendor import verify_dependencies
from samples import check_samples, implementations


def table(file,sep=','):
    with open(file) as f:
        return list(csv.DictReader(f,delimiter=sep))


def audit():
    verify_dependencies()
    rows=table('coverage.csv')
    tree=Path(os.environ['RUST_TREE'])
    files={str(p.relative_to(tree)) for p in (tree/'host/macos').rglob('*.rs')}
    assert len(files)==len(rows) and files=={r['rust_path'] for r in rows}
    trace=table('oracle/cases.tsv','\t')
    for row in rows:
        name=row['rust_path']
        assert len((tree/name).read_bytes().splitlines())==int(row['rust_lines']),name
        for p in row['k_paths'].split():
            assert Path(p).is_file(),p
        if row['kind']=='test':
            cases=[x['completed_calls'] for x in trace if x['rust_path']==name]
            assert (row['status']=='replayed')==bool(cases and all(cases)),name
        if row['status']=='partial':
            assert (Path('repro')/Path(name).with_suffix('.lsrk').name).is_file(),name
    print(len(rows),'files',sum(int(r['rust_lines']) for r in rows),'lines',
          Counter(r['status'] for r in rows),Counter(r['rung'] for r in rows))
    evidence=Path('evidence.json')
    e=json.loads(evidence.read_text())
    assert e['compiler']==os.environ['LASER_PIN'] and e['rust']==os.environ['EXACT3_PIN']
    import hashlib
    assert e['shared']['sha256']==hashlib.sha256(Path('shared/release.lsrk').read_bytes()).hexdigest()
    assert e['shared']['passed']==e['shared']['wasm32']['passed']>0
    assert e['shared']['rust_preflight_cases']==960
    assert e['rung3']==json.loads(Path('integration.json').read_text())
    host=json.loads(Path('host-evidence.json').read_text())
    assert e['rung1']['ir_hash']==host['ir_hash']
    assert host['compiler']==e['compiler']==json.loads(Path('bench.json').read_text())['compiler']
    assert host['order']['checked_returns']>0 and host['order']['rust_sort_exit']!=0
    assert len(host['order']['source_returns'])==2 and min(host['order']['source_returns'])>0
    assert host['order']['source_sort_exit'] and host['order']['source_discard_exit']
    from integrate import parity
    assert e['comparison']==parity(e['reference_failures'],e['rung3'])
    assert e['rung2']['refused'][' or c==92']==2
    assert e['rung2']['parsers']['launch_lists']==sum(5**i for i in range(8))
    assert e['rung2']['parsers']['duplicate_lists']>0
    assert 0<e['rung2']['parsers']['form_controls']<e['rung2']['parsers']['per_entry']
    for fault in ('while i<end/2:', 'var root=end/2'):
        assert e['rung2']['refused'][fault]>0
    assert e['wasm']['passed']==e['rung2']['replay']['passed']
    observed=e['rung3']['exact-macos']
    assert observed['trace']['observed']==sum(bool(r['completed_calls']) for r in trace)
    ops=set(observed['bypass']['entries'])
    assert set(observed['bypass']['discarded_returns'])==ops
    platform='darwin' if e['host'].lower().startswith(('darwin','macos')) else 'linux'
    assert not missing_returns(ops,platform) and not observed['bypass']['missing']
    assert set(observed['bypass']['supplemental_assertions'])==set(Path('oracle/probe-returns.txt').read_text().split())
    assert all(row['caught_by'] in ('libtest','supplemental Rust assertion') for row in observed['bypass']['entries'].values())
    for op in ops:
        assert missing_returns(ops-{op},platform)==[op],op
    print('checked bypasses',len(ops),Counter(v['caught_by'] for v in observed['bypass']['entries'].values()))
    counts={}
    survivors=[]
    totals=Counter()
    for p in implementations():
        sample=table(Path('oracle')/(p.stem+'-mutations.tsv'),'\t')
        lines=p.read_text().splitlines()
        for record in sample:
            assert record['file']==str(p)
            assert record['source'].strip()==lines[int(record['line'])-1].strip(),record
            if record['result']=='SURVIVED':survivors.append((str(p),record['line']))
        counts[p.stem]=dict(Counter(r['result'] for r in sample))
        totals.update(counts[p.stem])
    notes=table('mutation-survivors.tsv','\t')
    assert Counter(survivors)==Counter((r['file'],r['line']) for r in notes)
    print(len(counts),'implementation files',sum(totals.values()),totals)
    compilers=check_samples()
    print('sweep compilers',Counter(compilers.values()))
    if '--refresh-sweeps' in sys.argv:
        # Only refresh separately recorded kmutate data after the sweeps
        # finish. All test statuses, pins and other measurements stay intact.
        e['rung2']['recorded_sweeps']=counts
        e['rung2']['sweep_compilers']=compilers
        evidence.write_text(json.dumps(e,indent=2)+'\n')
    assert e['rung2']['recorded_sweeps']==counts
    assert e['rung2']['sweep_compilers']==compilers


if __name__=='__main__':audit()
