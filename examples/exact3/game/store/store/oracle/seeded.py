"""Reuse only the lead's identical portable mutation run.

The group stages the lead's driver with a cache around its one expensive
portable sweep. Owner mutations, all three replay arms, Lean, Wasm, stock
and adapted Rust, generated comparisons and entry controls always run.
"""
from pathlib import Path
import hashlib
import json


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(root,work,pin):
    files=[root/'oracle/run.py',root/'oracle/test_report.py',root/'oracle/records.py',
           root/'oracle/base/mutations.tsv',*sorted(root.glob('*/oracle/mutations.tsv')),
           *sorted(p for p in (root/'vendor').rglob('*') if p.is_file())]
    # The replay unit already includes every helper and packed observation.
    return dict(pin=pin,files={str(p.relative_to(root)):sha(p) for p in files},
                production=sha(work/'store.lsrk'),suite=sha(work/'replay.lsrk'),
                vectors=sha(work/'vectors.csv'))


def record(root,work,report):
    assert not report['failures']
    result=report['rung2']
    key=inputs(root,work,report['compiler_pin'])
    assert report['source_sha256']==key['production'] and result['sha256']==key['vectors']
    assert len(result['controls'])==len(report['commands']['controls'])
    assert len(result['rejected'])==len(report['commands']['mutants'])
    return dict(inputs=key,controls=result['controls'],rejected=result['rejected'])


def joined(run,here):
    path=here/'portable-mutations.json'
    cached=json.loads(path.read_text()) if path.exists() else {}
    original=run.portable_mutations

    def portable(production,replay,tests,r2):
        key=inputs(Path.cwd(),run.work,run.report['compiler_pin'])
        if cached.get('inputs')!=key:
            original(production,replay,tests,r2)
            return
        assert run.digest(production)==key['production']
        assert run.digest(production+'\n'+replay+'\n'+'\n'.join(tests.values()))==key['suite']
        labels={}
        faults=[]
        for file in [run.oracle/'mutations.tsv',*sorted(Path('.').glob('*/oracle/mutations.tsv'))]:
            for line in file.read_text().splitlines():
                label,name,old,_=line.split('\t')
                assert label in tests and production.count(old)==1
                labels[label]=True
                faults.append(name)
        assert list(labels)==cached['controls'] and faults==cached['rejected']
        assert len(faults)==len(set(faults)) and faults
        r2.update(controls=list(labels),rejected=faults,mutation_cache=key)
        print('Verified saved portable mutations',len(faults),key['suite'],flush=True)

    run.portable_mutations=portable
    try:
        run.check(False)
    except Exception as error:
        run.report['failures'].append(str(error))
        raise
    finally:
        run.portable_mutations=original
        run.report['commands']=run.steps
        Path('evidence.json').write_text(json.dumps(run.report,indent=2)+'\n')
    if 'mutation_cache' not in run.report['rung2']:
        fresh=record(Path.cwd(),run.work,run.report)
        path.write_text(json.dumps(fresh,indent=2)+'\n')
