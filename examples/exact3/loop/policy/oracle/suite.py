import os, shutil, subprocess, re, json, sys
from pathlib import Path
root=Path.cwd()
tree=Path(os.environ['RUST_TREE'])
base=Path(os.environ['CARGO_TARGET_DIR'])/'policy'/'selected'
dest=base/'workspace'
sources=dest/'loop/src'
traces=base/'calls'
args=['cargo','test','--offline','--locked','-p','exact-loop','--no-fail-fast','--lib','--test','pieces','--',
      'pieces::','policy_owner_vectors','syntax_examples','apple_union_input','queue::tests::growth::','queue::owner_coverage::','the_public_table_transition','--test-threads=1']

def install(kind):
    if not (dest/'.git').is_dir():
        shutil.copytree(tree,dest,ignore=shutil.ignore_patterns('.git','target'),dirs_exist_ok=True,symlinks=True)
        for cmd in [['git','init','-q'],['git','add','--force','.']]:
            subprocess.run(cmd,cwd=dest,check=True)
    for name in ['owners.rs','pieces.rs']:
        shutil.copyfile(tree/'loop/src'/name,sources/name)
    shutil.copyfile(tree/'loop/build.rs',dest/'loop/build.rs')
    if kind=='adapter': adapt()
    if kind=='capture':
        traces.write_text('')
        f=sources/'owners.rs'
        f.write_text(f.read_text().replace('fn authorize(', 'fn stock_authorize(')
            .replace('fn shared_file(', 'fn stock_shared_file(')
            .replace('fn parse(', 'fn stock_parse(')+'\n'+Path('oracle/observed.rs').read_text()+
            '\n'+Path('oracle/owner_probes.rs').read_text())
        f=sources/'pieces.rs'
        f.write_text(f.read_text().replace('pub use exact_piece_table::{ceilings, transition, validate};','')
            .replace('fn check_transition_with_changed(','fn stock_transition(')
            .replace('fn replay_bounds(','fn stock_bounds(')+'\n'+Path('oracle/capture.rs').read_text())
    for name in ['src/pieces/tests.rs','src/queue/tests/growth.rs','src/queue/owner_coverage_tests.rs','tests/pieces.rs']:
        assert (dest/'loop'/name).read_bytes()==(tree/'loop'/name).read_bytes()

def suite(kind):
    install(kind)
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(base/'tests'))
    if kind=='capture':
        (base/'owners').write_text('')
        env.update(LO_POLICY_RECORD=str(traces),LO_OWNER_RECORD=str(base/'owners'))
    if kind=='adapter':
        with (sources/'owners.rs').open('a') as f:
            f.write('\n'+Path('oracle/witness.rs').read_text())
        (base/'trace').write_text('')
        env['LO_POLICY_TRACE']=str(base/'trace')
    log=base/(kind+'.log')
    with log.open('w') as stream:
        p=subprocess.run(args,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    lines=log.read_text()
    results=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',lines,re.M))
    print(kind,p.returncode,len(results),[n for n,s in results.items() if s!='ok'],flush=True)
    # A lib failure must not suppress the public integration binary.
    failures=sum(v=='FAILED' for v in results.values())
    summaries=re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed;',lines,re.M)
    if (p.returncode!=(101 if failures else 0) or not results or len(summaries)!=2 or
        sum(int(a)+int(b) for a,b in summaries)!=len(results) or
        sum(int(b) for a,b in summaries)!=failures or
        'the_public_table_transition_keeps_its_two_arguments' not in results):
        raise RuntimeError(lines[-2500:])
    check_gates(results,lines)
    return results

# The only two stock failures observed in the independent run. A panic
# somewhere else, including in the adapter, is never a matching verdict.
gates={
    'queue::tests::growth::a_fold_alone_lands_through_the_queue':292,
    'queue::tests::growth::lane_merges_main_then_three_lanes_land_in_sequence':204,
}

def check_gates(results,lines):
    for name,status in results.items():
        if status=='ok': continue
        assert name in gates,name
        block=lines.split('---- '+name+' stdout ----',1)[1].split('---- ',1)[0]
        assert f'growth.rs:{gates[name]}:' in block and 'check-failed: the integrated gate failed' in block,block

def adapt():
    path=sources/'owners.rs'
    shutil.copyfile('oracle/adapter/owners.rs',path)
    src=(tree/'loop/src/pieces.rs').read_text()
    constants=src[src.index('pub(crate) const REPLAY:'):src.index('pub(crate) fn replay_bounds')]
    (sources/'pieces.rs').write_text(constants+Path('oracle/adapter/pieces.rs').read_text())
    build=dest/'loop/build.rs'
    build.write_text((tree/'loop/build.rs').read_text().replace('fn main() {','''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("POLICY_BUILD"));
        println!("cargo:rustc-link-lib=static=policy");
        println!("cargo:rerun-if-changed={}/libpolicy.a", env!("POLICY_BUILD"));'''))

def bypass(tests):
    lines=(base/'adapter.log').read_text()
    lib,public=re.findall(r'Running (?:unittests src/lib.rs|tests/pieces.rs) \((.*)\)',lines)
    entries=set(re.findall(r'entered\("([^"]+)"\)', ''.join(
        p.read_text() for p in Path('oracle/adapter').glob('*.rs'))))
    hits={}
    for line in (base/'trace').read_text().splitlines():
        case,key=line.rsplit(' ',1)
        if case in tests: hits.setdefault(key,[]).append(case)
    assert set(hits)<=entries
    witness='owners::policy_calls_without_gate'
    def execute(binary,case,key=None):
        env=os.environ.copy()
        if key: env['LO_POLICY_DISABLE']=key
        res=subprocess.run([dest/binary,'--exact',case],cwd=dest,text=True,
            env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if key:
            assert res.returncode and 'policy entry disabled '+key in res.stdout and ' ... FAILED' in res.stdout,res.stdout[-600:]
        else:
            assert not res.returncode and case+' ... ok' in res.stdout,res.stdout[-600:]
    execute(lib,witness)
    disabled={}
    for key in sorted(entries):
        execute(lib,witness,key)
        case=next((c for c in hits.get(key,[]) if tests[c]=='ok'),None)
        if case:
            execute(public if case.startswith('the_public') else lib,case,key)
        else:
            # Missing production calls are only possible with failed stock cases.
            assert 'FAILED' in tests.values(),key
        disabled[key]=case or witness
    growth={s for s in tests if s.startswith('queue::tests::growth::')}
    return dict(calls={k:len(v) for k,v in hits.items()},bypasses=disabled,
                independent=dict(witness=witness,refused=len(disabled)),
                without_policy=sorted(growth-set(sum(hits.values(),[]))))

def compare_results(tests,captured,adapted):
    assert tests==adapted,sorted(set(tests.items())^set(adapted.items()))
    assert all(captured.get(k)==v for k,v in tests.items())
    assert all(v=='ok' for k,v in captured.items() if k not in tests)
    return sorted(k for k,v in tests.items() if v=='FAILED')

def records():
    rows={}
    for line in traces.read_bytes().splitlines():
        case,data=line.split(b'\t',1)
        rows.setdefault(case.decode(),set()).add(data)
    return rows

def compare_vectors(rows,failed,refresh):
    path=Path('oracle/pieces.jsonl')
    provenance=Path('oracle/cases.json')
    unique=sorted(set().union(*rows.values()))
    if refresh:
        assert not failed
        shutil.copyfile(base/'owners', 'oracle/owners.jsonl')
        path.write_bytes(b'\n'.join(unique)+b'\n')
        origins={k:sorted(unique.index(v) for v in vs) for k,vs in rows.items()}
        provenance.write_text(json.dumps(origins,sort_keys=True,indent=2)+'\n')
    assert (base/'owners').read_bytes()==Path('oracle/owners.jsonl').read_bytes()
    expected=path.read_bytes().splitlines()
    origins=json.loads(provenance.read_text())
    assert set().union(*map(set,origins.values()))==set(range(len(expected)))
    assert set(rows)<=set(origins)
    for k,indexes in origins.items():
        seen=rows.get(k,set())
        want={expected[i] for i in indexes}
        if k in failed:
            assert seen<=want,k
        else:
            assert seen==want,k
    # Always replay the entire committed corpus, including any calls
    # downstream of a failed stock gate. Report which were not recaptured.
    return dict(captured=len(unique),unreached=[i for i,v in enumerate(expected) if v not in unique])

def compare(refresh=False):
    base.mkdir(exist_ok=True)
    tests=suite('stock')
    captured=suite('capture')
    adapted=suite('adapter')
    failed=compare_results(tests,captured,adapted)
    evidence=compare_vectors(records(),failed,refresh)
    return dict(command=' '.join(args),stock=len(tests),capture=len(captured),adapter=len(adapted),
                stock_failures=failed,adapter_failures=sorted(k for k,v in adapted.items() if v=='FAILED'),
                capture_failures=sorted(k for k,v in captured.items() if v=='FAILED'),vectors=evidence,
                trace=bypass(tests),cases=sorted(tests))

def complete():
    base.mkdir(exist_ok=True)
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--no-fail-fast','--','--test-threads=1']
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(base/'tests'))
    import full
    statuses={}
    for kind in ['stock','adapter']:
        install(kind)
        log=base/(kind+'-full.log')
        with log.open('w') as stream:
            status=subprocess.run(cmd,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
        statuses[kind]=status.returncode
        print(kind,status.returncode,flush=True)
    return full.summarize(base,' '.join(cmd),statuses)
