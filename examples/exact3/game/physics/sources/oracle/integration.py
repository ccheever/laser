"""Run complete consumers on both trees. Report differential agreement and rung 3 independently."""
from pathlib import Path
import hashlib, json, os, re
import overlay
from concurrent.futures import ThreadPoolExecutor

def comparison(output):
    tests=[]
    tier=target=''
    for line in output.splitlines():
        if line.startswith('     Running ') or line.lstrip().startswith('Doc-tests '):
            match=re.search(r'exact[-_]game[-_]physics[-_]([23]d)',line)
            tier=match[1] if match else ''
            target=line.strip().split(' (')[0]
        case=re.match(r'^test (.+?) \.\.\. (ok|FAILED|ignored)\b',line)
        if case: tests.append((tier,target,*case.groups()))
    tests.sort()
    failures={}
    for name,trace in re.findall(r'^---- (.+?) stdout ----\n(.*?)(?=^---- |^failures:|^test result:|\Z)',output,re.M|re.S):
        sides=re.findall(r'^ *(left|right): (.*)$',trace,re.M)
        summary={'assertion':next((line for line in trace.splitlines() if 'assertion' in line),'')}
        location=re.search(r'panicked at (.*):$',trace,re.M)
        if location: summary['source']=location[1]
        if sides:
            for side,value in sides:
                summary[side]={'prefix':value[:90],'sha256':hashlib.sha256(value.encode()).hexdigest()}
            if len(sides)==2 and all(v.startswith('[') for _,v in sides):
                a,b=[json.loads(v) for _,v in sides]
                summary['lengths']=[len(a),len(b)]
                summary['first_difference']=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b)))
        else:
            summary['output']=trace[:350]
        failures[name]=summary
    return tests,failures

def integrated(run,evidence):
    evidence['shared']=json.loads(run('python3','-B','shared/check.py',cwd=overlay.root.parent))
    from probe import probe
    evidence['ordered_index']=probe(run)
    original=Path(os.environ['RUST_TREE']).resolve()/'game'
    packages=['-p','exact-game-physics-2d','-p','exact-game-physics-3d']
    def test(cwd,*args,label):
        return run('cargo','test','--offline','--locked',*args,cwd=cwd,label=label)
    def dependents(cwd,label):
        target=overlay.base/('control' if label=='stock' else 'integrate')
        output=test(cwd,'--target-dir',target,'--no-fail-fast',*packages,'--','--test-threads=2',label=label)
        cases,failures=comparison(output)
        evidence[label]=dict(failures=failures,case_count=len(cases),
            outcomes_sha256=hashlib.sha256(json.dumps(cases).encode()).hexdigest())
        evidence[label]['packages']={tier:{status:sum(t==tier and result==status for t,_,_,result in cases)
            for status in ['ok','FAILED','ignored']} for tier in sorted(set(t for t,_,_,_ in cases))}
        print(label,'failures',list(failures),flush=True)
        return cases,failures
    from binding_probe import observe
    expected=observe(overlay.game,run)
    overlay.adapter()
    game=overlay.game
    for sub in ('2d','3d','sources'):
        for path in (original/'physics'/sub/'tests').rglob('*.rs'):
            assert path.read_bytes()==(game/path.relative_to(original)).read_bytes()
    assert (original/'physics/sources/src/slots_tests.rs').read_bytes()==(overlay.crate/'src/slots_tests.rs').read_bytes()
    test(game,'-p','exact-game-physics-sources',label='sources')
    # The two Cargo processes have disjoint source and output trees.
    # Use at most four build jobs combined on the lane machine.
    workers=2 if int(os.environ.get('CARGO_BUILD_JOBS','4'))<=2 else 1
    with ThreadPoolExecutor(max_workers=workers) as pool:
        control=pool.submit(dependents,original,'stock')
        adapted=pool.submit(dependents,game,'adapter')
        stock,bridged=control.result(),adapted.result()
    for entry in evidence['commands']:
        entry['command']=entry['command'].replace(str(overlay.base),'$CARGO_TARGET_DIR')
    test(game,*packages,'--test','source_ground','--','--ignored','--test-threads=2',label='wide')
    evidence['same_outcomes_and_assertions']=bool(stock[0]) and stock==bridged
    from skip import challenges
    challenges(game,overlay.base/"target/ps_audit/adapter.log",evidence)
    assert observe(game,run)==expected
    evidence['binding_reference']=expected
    scratch={key for key in expected if key.startswith("scratch_")}
    assert len(scratch)==3 and len(expected)==12
    for entry,affected in [('ps_check_binding',set(expected)-scratch-{'valid','dead_root'}),('ps_root',{'dead_root'}),('ps_scratch',scratch)]:
        skipped=observe(game,run,skip=entry)
        changed=[key for key in expected if expected[key]!=skipped[key]]
        assert set(changed)==affected,(entry,changed)
        evidence['skip'][entry]=dict(binary='ps_binding',failed=changed)
    calls=set().union(*evidence['adapter_entries'].values())
    checked=set(evidence['skip'])|set(evidence['ordered_index']['owner_skips'])|set(evidence['ordered_index']['entry_skips'])
    # The linked window driver independently checks all three ps_bounds
    # operations and ps_project, with the bypass disabled and enabled.
    checked.update(('ps_bounds','ps_project'))
    assert calls<=checked,sorted(calls-checked)
    evidence['adapter_bypasses']=dict(entries=len(calls),refused=len(calls&checked),
        direct_only=sorted(calls-set(evidence['skip'])-{'ps_bounds','ps_project'}))
    print('Matching cases and assertions:',evidence['same_outcomes_and_assertions'])
    suites={row['suite']:row for row in evidence['commands'] if 'suite' in row}
    assert set(suites)=={'sources','wide','stock','adapter'}
    evidence['rung3_passed']=evidence['same_outcomes_and_assertions'] and all(
        row['exit']==0 and row['passed']>0 for row in suites.values())
    # Differential success requires the identical failing tests AND operands.
    # A build failure, crash, missing suite or new failed assertion never qualifies.
    def completed(label):
        result=suites[label]
        failures=evidence[label]['failures']
        assert result['passed'] and result['failed']==len(failures),label
        return result['exit']==(101 if failures else 0)
    return (evidence['same_outcomes_and_assertions'] and completed('stock') and completed('adapter')
            and all(suites[n]['exit']==0 and suites[n]['passed']>0 for n in ('sources','wide')))
