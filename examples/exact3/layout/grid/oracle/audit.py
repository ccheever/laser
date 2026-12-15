"""Check the recorded solver claims against this checkout, without compiling."""
import csv
import hashlib
import json
from collections import Counter
from pathlib import Path

import groups


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def rows(name, delimiter='\t'):
    with open(name) as f:
        return list(csv.DictReader(f, delimiter=delimiter))


def sample(names):
    faults = rows('oracle/mutation-sample.tsv') + rows('oracle/provider-mutation-sample.tsv')
    reasons = rows('mutation-survivors.tsv')
    faults += rows('tracks/oracle/kmutate.tsv')
    reasons += [r for r in rows('tracks/mutation-survivors.tsv') if r['origin']=='kmutate']
    files = [str(p) for name in names for p in Path(name).glob('*.lsrk')]
    assert set(files) == {r['file'] for r in faults}
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    # Two comparisons on one line can have identical edits. Require a
    # separate explanation for every occurrence, including duplicates.
    assert Counter(map(key,reasons)) == Counter(key(r) for r in faults if r['result']=='SURVIVED')
    assert all(row['reason'] for row in reasons)
    for r in faults:
        line = Path(r['file']).read_text().splitlines()[int(r['line']) - 1]
        assert line.strip() == r['source'].strip(), r
        if r['result'] != 'refused':
            assert r['result'] == 'SURVIVED', r
    return len(files), Counter(r['result'] for r in faults)


def replay_checks(group, result):
    assert set(result['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}, group
    lines=(group/'oracle/mutations.tsv').read_text().splitlines()
    faults=[line.split('\t') for line in lines]
    rejected=result['rejected']
    assert len(rejected)==len(lines)>0, group
    if group.name=='tracks':
        assert [row[0] for row in faults]==rejected
        assert result['sha256']==digest((group/'oracle/vectors.tsv').read_text())
    elif group.name=='sizing':
        expected=[dict(refused_by=row[0],mutation=row[1]) for row in faults]
        assert expected==rejected
        for key in ('traces','fractional'):
            assert result['vectors_sha256'][key]==digest((group/'oracle'/(key+'.tsv')).read_text())
    elif group.name=='place':
        expected=[[s.replace(r'\t','\t') for s in row[1:]] for row in faults]
        assert expected==[item[:2] for item in rejected]
        assert all(item[2]>0 for item in rejected)
    else:
        assert lines==rejected, group
    return len(rejected)


def validate(rust, names):
    landed = groups.inventory(rust)
    data = json.loads(Path('evidence.json').read_text())
    assert data['schema']['sha256'] == hashlib.sha256(groups.schema.read_bytes()).hexdigest()
    assert data['groups'] == {p.name: 0 for p in landed}
    assert data['joined']['sources'] == list(map(str, groups.sources(landed)))
    assert data['joined']['sha256'] == digest(groups.production(landed, names))
    assert data['rung1']['source_sha256'] == digest(names + Path('names/owner.lsrk').read_text())
    assert data['rung2']['vector_sha256'] == digest(Path('oracle/vectors.tsv').read_text())
    sources=groups.provider_sources()
    for key,(unit,_) in sources.items():
        assert digest(unit)==data['providers'][key]['sha256'],key
    total=replay_checks(Path('.'),data['rung2'])
    for group in landed:
        run = data['group_evidence'][group.name]
        total+=replay_checks(group,run['rung2'])
        for key in ('rust', 'compiler', 'rustc'):
            assert run[key] == data[key], (group, key, run[key], data[key])
        if group.name in ('geometry','place','lanes','support','lane_updates','patch','position','simple','frame'):
            assert run == groups.summary(group,group/'evidence.json',False)
        if group.name=='frame':
            code=groups.production([Path('geometry')],groups.schema.read_text(),distribution=False)
            code=code.replace('@export_abi\n','')+'\n'+'\n'.join(p.read_text() for p in groups.sources([group]))
            assert digest(code)==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['rung2']['vectors']==run['rung2']['wasm']
        if group.name=='geometry':
            code=groups.production([group],groups.schema.read_text(),distribution=False)
            code+='\n'+(group/'oracle/boundary.lsrk').read_text()
            assert digest(code)==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['adapter_rows']
        if group.name=='lanes':
            code=groups.production([Path('geometry'),Path('place'),group],groups.schema.read_text(),distribution=False)
            owner=code.replace('@export_abi\n','').replace('pub fn ','fn ')+'\n'+(group/'owner.lsrk').read_text()
            assert digest(code)==run['rung1']['source_sha256']
            assert digest(owner)==run['rung1']['waterfall']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']==run['rung2']['wasm']
            assert run['harvest']['cases']==data['rung3']['lanes_cases']
            assert len(run['harvest']['cases'])==8
            from runpy import run_path
            traces=run_path('lanes/oracle/scenarios.py')['traces']
            assert (group/'oracle/phases.tsv').read_text().splitlines()==list(traces())
            assert run['owner_cycles']==len(list(traces()))
        if group.name=='simple':
            deps='\n'.join(Path(f).read_text() for f in ['vendor/layout/api/shared.lsrk','vendor/layout/unit/types.lsrk','vendor/layout/unit/lib.lsrk'])
            code=deps.replace('@export_abi\n','')+'\n'+'\n'.join(f.read_text() for f in groups.sources([group]))
            assert digest(code)==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            traces=(group/'oracle/traces.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert digest(traces)==run['trace_coverage']['sha256']
            assert len(traces.splitlines())==run['trace_coverage']['traces']
            assert len(vectors.splitlines())==run['harvest']['distinct']
            assert run['rung2']['wasm']==len(vectors.splitlines())+len(traces.splitlines())
            assert run['adapter_rows']==dict(decisions={'1':92,'0':62},snapshots=110)
            assert run['harvest']['cases']==data['rung3']['patch_cases']
        if group.name=='position':
            assert run['adapter_rows']==216
            assert digest(groups.position_source())==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']==run['rung2']['wasm']
            assert Counter(row.split('\t')[0] for row in vectors.splitlines())==run['harvest']['kinds']
        if group.name=='patch':
            assert digest(groups.patch_source())==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']
            assert Counter(row.split('\t')[0] for row in vectors.splitlines())==run['harvest']['kinds']
            assert run['harvest']['cases']==data['rung3']['patch_cases']
            traces=(group/'oracle/traces.tsv').read_text()
            assert digest(traces)==run['trace_coverage']['sha256']
            assert len(traces.splitlines())==run['trace_coverage']['traces']
            assert run['rung2']['wasm']==run['harvest']['distinct']+run['trace_coverage']['traces']
        if group.name=='lane_updates':
            assert digest(groups.update_source())==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']==run['rung2']['wasm']
            assert Counter(row.split('\t')[0] for row in vectors.splitlines())==run['harvest']['kinds']
            assert run['harvest']['cases']==data['rung3']['lanes_cases']
            from runpy import run_path
            traces=run_path('lane_updates/oracle/scenarios.py')['traces']
            assert (group/'oracle/traces.tsv').read_text().splitlines()==list(traces())
            assert run['owner_traces']==len(list(traces()))
        if group.name=='support':
            code=groups.production([Path('geometry'),group],groups.schema.read_text(),distribution=False)
            owner=groups.schema.read_text()+'\n'+(group/'guards.lsrk').read_text()+'\n'+(group/'owner.lsrk').read_text()
            assert digest(code)==run['rung1']['source_sha256']
            assert digest(owner)==run['rung1']['holds']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            kinds=Counter(r.split('\t')[0] for r in vectors.splitlines())
            assert kinds['7']==run['owner_cycles']
            extra=json.loads(Path('oracle/handoffs.json').read_text())
            for key in ('rust','compiler','rustc','rung3'):
                assert extra[key]==data[key],key
            assert extra['support_handoffs']==dict(pool=kinds['6'],release=kinds['7'])
            tree=Path('tracks/oracle/uncached-seed-1.txt')
            assert extra['ignored_block']['identical_tree_output']==hashlib.sha256(tree.read_bytes()).hexdigest()
            assert sum(kinds[str(i)] for i in range(1,6))==data['rung3']['support_adapter_rows']
        if group.name=='place':
            files=groups.sources([group])
            base=groups.schema.read_text()+''.join(f.read_text() for f in files[:2])
            assert digest(base)==run['rung1']['source_sha256']
            machine=base+''.join(f.read_text() for f in files[2:])
            machine=machine.replace('@export_abi\n','').replace('pub fn ','fn ')
            assert digest(machine+(group/'owner.lsrk').read_text())==run['rung1']['cells']['source_sha256']
            stress=json.loads((group/'oracle/stress.json').read_text())
            assert stress['rung1']==run['rung1']
    integration = data['rung3']
    coverage = groups.coverage_rows()
    complete = {r['rust_path'] for r in coverage if r['kind']=='src' and r['rung']=='3'}
    assert complete == set(integration['bypassed'])
    partial = {r['rust_path'] for r in coverage if r['kind']=='src' and r['status']=='partial'}
    assert partial == set(integration['partial'])
    for path, methods in integration['partial'].items():
        assert methods and len(methods)==len(set(methods)),path
    for crate in ('exact-layout-grid','exact-layout-block'):
        tests = integration[crate]
        assert tests['passed'] > 0 and not tests['failed']
    print('Group paths, source manifests, compiler pins and coverage agree')
    print('Rung 3 modules',len(complete),'of',sum(r['kind']=='src' for r in coverage))
    print('Fixed mutations rejected',total)
    print('Sampled K files and outcomes', *sample(['names', *landed]))
