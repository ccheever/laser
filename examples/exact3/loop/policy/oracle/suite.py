import os, shutil, subprocess, re, json, sys
from pathlib import Path
root=Path.cwd()
tree=Path(os.environ['RUST_TREE'])
base=Path(os.environ['CARGO_TARGET_DIR'])/'policy'
dest=base/'workspace'
sources=dest/'loop/src'
traces=base/'calls'
args=['cargo','test','--offline','--locked','-p','exact-loop','--lib','--test','pieces','--',
      'pieces::','queue::tests::growth::','queue::owner_coverage::','the_public_table_transition','--test-threads=1']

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
        f=sources/'pieces.rs'
        f.write_text(f.read_text().replace('ceilings, transition, validate','ceilings, validate')
            .replace('fn check_transition_with_changed(','fn stock_transition(')
            .replace('fn replay_bounds(','fn stock_bounds(')+'\n'+Path('oracle/capture.rs').read_text())
    for name in ['src/pieces/tests.rs','src/queue/tests/growth.rs','src/queue/owner_coverage_tests.rs','tests/pieces.rs']:
        assert (dest/'loop'/name).read_bytes()==(tree/'loop'/name).read_bytes()

def suite(kind):
    install(kind)
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(base/'tests'))
    if kind=='capture': env['LO_POLICY_RECORD']=str(traces)
    if kind=='adapter':
        (base/'trace').write_text('')
        env['LO_POLICY_TRACE']=str(base/'trace')
    log=base/(kind+'.log')
    with log.open('w') as stream:
        p=subprocess.run(args,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    lines=log.read_text()
    results=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',lines,re.M))
    print(kind,p.returncode,len(results),[n for n,s in results.items() if s!='ok'],flush=True)
    if not results: raise RuntimeError(lines[-2500:])
    return results

if __name__=='__main__':
    suite('stock')
    suite('capture')

def adapt():
    src=(tree/'loop/src/pieces.rs').read_text()
    constants=src[src.index('pub(crate) const REPLAY:'):src.index('pub(crate) fn replay_bounds')]
    (sources/'pieces.rs').write_text(constants+Path('oracle/adapter/pieces.rs').read_text())
    build=dest/'loop/build.rs'
    build.write_text((tree/'loop/build.rs').read_text().replace('fn main() {','''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("POLICY_BUILD"));
        println!("cargo:rustc-link-lib=static=policy");
        println!("cargo:rerun-if-changed={}/libpolicy.a", env!("POLICY_BUILD"));'''))
