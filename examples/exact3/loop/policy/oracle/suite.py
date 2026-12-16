import os, shutil, subprocess, re, json, sys
from pathlib import Path
root=Path.cwd()
tree=Path(os.environ['RUST_TREE'])
base=Path(os.environ['CARGO_TARGET_DIR'])/'policy'/'selected'
dest=base/'workspace'
sources=dest/'loop/src'
traces=base/'calls'
args=['cargo','test','--offline','--locked','-p','exact-loop','--lib','--test','pieces','--',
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
        (base/'trace').write_text('')
        env['LO_POLICY_TRACE']=str(base/'trace')
    log=base/(kind+'.log')
    with log.open('w') as stream:
        p=subprocess.run(args,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    lines=log.read_text()
    results=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',lines,re.M))
    print(kind,p.returncode,len(results),[n for n,s in results.items() if s!='ok'],flush=True)
    if p.returncode or not results: raise RuntimeError(lines[-2500:])
    return results

def adapt():
    path=sources/'owners.rs'
    structs=path.read_text().split('impl Owners {')[0].split('use crate::{under, units::Unit, validate_path};')[1]
    path.write_text(structs.replace('use std::collections::BTreeSet;','')+Path('oracle/adapter/owners.rs').read_text())
    src=(tree/'loop/src/pieces.rs').read_text()
    constants=src[src.index('pub(crate) const REPLAY:'):src.index('pub(crate) fn replay_bounds')]
    (sources/'pieces.rs').write_text(constants+Path('oracle/adapter/pieces.rs').read_text())
    build=dest/'loop/build.rs'
    build.write_text((tree/'loop/build.rs').read_text().replace('fn main() {','''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("POLICY_BUILD"));
        println!("cargo:rustc-link-lib=static=policy");
        println!("cargo:rerun-if-changed={}/libpolicy.a", env!("POLICY_BUILD"));'''))

def bypass():
    lines=(base/'adapter.log').read_text()
    lib,public=re.findall(r'Running (?:unittests src/lib.rs|tests/pieces.rs) \((.*)\)',lines)
    entries=set(re.findall(r'entered\("([^"]+)"\)', ''.join(
        p.read_text() for p in Path('oracle/adapter').glob('*.rs'))))
    hits={}
    for line in (base/'trace').read_text().splitlines():
        case,key=line.rsplit(' ',1)
        if '::' in case or case.startswith('the_public'): hits.setdefault(key,[]).append(case)
    assert entries==set(hits),(entries,hits.keys())
    disabled={}
    for key in sorted(entries):
        case=hits[key][0]
        binary=public if key=='public' else lib
        res=subprocess.run([dest/binary,'--exact',case],cwd=dest,text=True,
            env=dict(os.environ,LO_POLICY_DISABLE=key),stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert res.returncode and 'policy entry disabled '+key in res.stdout and ' ... FAILED' in res.stdout,res.stdout[-600:]
        disabled[key]=case
    growth={s for s in re.findall(r'^test (queue::tests::growth::\S+) \.\.\. ok',lines,re.M)}
    return dict(calls={k:len(v) for k,v in hits.items()},bypasses=disabled,
                without_policy=sorted(growth-set(sum(hits.values(),[]))))

def compare(refresh=False):
    base.mkdir(exist_ok=True)
    tests=suite('stock')
    captured=suite('capture')
    assert all(v=='ok' and captured.get(k)==v for k,v in tests.items())
    assert all(v=='ok' for v in captured.values())
    if refresh:
        shutil.copyfile(base/'owners', 'oracle/owners.jsonl')
        unique=sorted(set(traces.read_bytes().splitlines()))
        Path('oracle/pieces.jsonl').write_bytes(b'\n'.join(unique)+b'\n')
    assert (base/'owners').read_bytes()==Path('oracle/owners.jsonl').read_bytes()
    assert sorted(set(traces.read_bytes().splitlines()))==Path('oracle/pieces.jsonl').read_bytes().splitlines()
    adapted=suite('adapter')
    assert tests==adapted
    return dict(command=' '.join(args),stock=len(tests),capture=len(captured),adapter=len(adapted),
                trace=bypass(),cases=sorted(tests))

def complete():
    base.mkdir(exist_ok=True)
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--no-fail-fast','--','--test-threads=1']
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(base/'tests'))
    result={'command':' '.join(cmd)}
    for kind in ['stock','adapter']:
        install(kind)
        log=base/(kind+'-full.log')
        with log.open('w') as stream:
            status=subprocess.run(cmd,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
        data=log.read_text()
        cases=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',data,re.M)
        assert cases,data[-1200:]
        result[kind]=dict(exit=status.returncode,pass_count=sum(v=='ok' for k,v in cases),
            failures=[k for k,v in cases if v=='FAILED'],ignored=sum(v=='ignored' for k,v in cases))
        print(kind,result[kind],flush=True)
    (base/'full.json').write_text(json.dumps(result,indent=2)+'\n')
    return result
