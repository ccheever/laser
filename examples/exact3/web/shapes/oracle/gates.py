"""Reconcile the completed checks. Distinguish stock parity from a passing integration suite."""
import json
import os
from pathlib import Path
from live import check_link
from samples import verified


def matches_stock(row):
    if not row.get('passed') or 'failed' not in row:
        return False
    if not row['exit']:
        return not row['failed'] and not row['failed_names']
    control=row.get('stock',{})
    names=row['failed_names']
    return (row['exit']==control.get('exit')==101 and
            0<len(set(names))==row['failed']==control.get('failed') and
            not control.get('passed') and names==control.get('failed_names') and
            all(control.get(key)==[] for key in ('only_linked','only_stock',
                                                  'location_differences','message_differences')))


def require(evidence, focused, assigned):
    projection=json.loads(Path('row/evidence.json').read_text())
    positive=json.loads(Path('row/linked.json').read_text())
    assert projection['compiler']==positive['compiler']==evidence['compiler']
    assert positive['index_calls']==positive['index_reads']==5
    assert positive['value_projections']==positive['passed']==1 and not positive['exit']
    assert projection['tests']['ok'] and projection['differential']>=1000000
    assert projection['bypass_refused'] and projection['answer_fault_refused']
    assert projection['wasm_vectors']==len(Path('row/cases.tsv').read_text().splitlines())
    project_audit=projection['audit']
    assert project_audit['refused']+len(project_audit['supplemental'])==project_audit['sampled']==40
    assert evidence['compiler']==os.environ['K_PIN']
    assert evidence['exact3']==os.environ['EXACT3_PIN']
    assert evidence['index_comparisons']==evidence['state_checks']['per_group']>=1000000
    assert evidence['state_faults_refused']==[f'{name}_{key}' for name in ('index','list','piece') for key in ('calls','reads')]
    assert evidence['tests']['ok'] and evidence['differential']
    assert evidence['bypass_refused_ops']==len(evidence['vectors'])
    assert evidence['rust_substitutions_refused']==sorted(map(int,evidence['vectors']))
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
    assert set(evidence['missing_reads_refused'])==set(map(int,web['runtime']['completed']))
    print('All assigned cases, eleven linked operations, Rust-body control and mutation checks passed.')
    for name,row in linked.items():
        if not matches_stock(row):
            raise SystemExit(f'Unmatched failure in {name}. See evidence.json and oracle/failures.')
        if row['failed']:
            print(f"{name} has {row['failed']} failures reproduced by stock. Rung 3 remains open.")
    assert evidence['integration_passed']==all(not r['exit'] for r in linked.values())
    assert evidence['stock_parity']


if __name__=='__main__':
    evidence=json.loads(Path('evidence.json').read_text())
    dependencies=json.loads(Path('dependencies.json').read_text())
    assert all(dependencies[key]==evidence[key] for key in ('compiler','exact3','joined','vectors','generated'))
    require(evidence,dependencies['assigned'],json.loads(Path('focused.json').read_text()))
