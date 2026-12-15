"""Reconcile the completed checks. A matching stock failure stays red."""
import json
import os
from pathlib import Path
from live import check_link
from samples import verified


def require(evidence, focused, assigned):
    assert evidence['compiler']==os.environ['K_PIN']
    assert evidence['exact3']==os.environ['EXACT3_PIN']
    assert evidence['tests']['ok'] and evidence['differential']
    assert evidence['bypass_refused_ops']==len(evidence['vectors'])
    assert set(evidence['mutant_refused_ops'])==set(map(int,evidence['vectors']))
    assert evidence['audit_factory_faults']==['m07','m09','m17']
    assert assigned['compiler']==evidence['compiler']
    assert assigned['passed']==len(assigned['cases'])==17
    files=sorted(p.name for p in Path('.').glob('*.lsrk'))
    samples=verified(files)
    assert sorted(samples)==files
    audit=evidence['audit']
    assert audit==json.loads(Path('audit.json').read_text())
    assert not audit['unexpected'] and not audit['errors'] and audit['supplement']['ok']
    assert audit['sample_compilers']=={k:v['compiler'] for k,v in samples.items()}
    assert audit['sampled']==audit['refused']+audit['equivalent']+audit['supplemental_refusals']
    assert check_link(focused)
    control=evidence['stock_body_fault']
    assert control['rejected'] and not check_link(control['jobs'])
    for i,count in enumerate([9,8]):
        for jobs in (focused,control['jobs']):
            row=jobs[str(i)]
            assert row['exit']==0 and row['passed']==count and not row['failed']
        assert not any(control['jobs'][str(i)]['runtime']['completed'].values())
    linked=evidence['integration']
    web=linked['exact-static-web']
    dependent=linked['exact-web-routes-check']
    assert check_link({'0':web},full=True),web['runtime']
    print('All assigned cases, eleven linked operations, Rust-body control and mutation checks passed.')
    if any(row['exit'] or not row.get('passed') or row.get('failed') for row in (web,dependent)):
        raise SystemExit('Integration failed. See evidence.json and oracle/failures.')


if __name__=='__main__':
    evidence=json.loads(Path('evidence.json').read_text())
    dependencies=json.loads(Path('dependencies.json').read_text())
    assert all(dependencies[key]==evidence[key] for key in ('compiler','exact3','joined','vectors','generated'))
    require(evidence,dependencies['assigned'],json.loads(Path('focused.json').read_text()))
