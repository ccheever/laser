from pathlib import Path
import shutil,os,subprocess
cmd='cargo test --locked --offline --no-fail-fast -p exact-core-plan -p exact-core-cost -- --test-threads=2'.split()
def execute(mode,rust,work):
    dest=work/'overlay'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('target','.git','node_modules'))
    crate=Path('engine/core-plan')
    src=dest/crate/'src'
    for f in ['inspection.rs','lists.rs','lists/cells.rs','lists/margin.rs','../build.rs']:
        shutil.copyfile(rust/crate/'src'/f,src/f)
    env=dict(os.environ,EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work/(mode+'.tsv')),CARGO_PROFILE_TEST_DEBUG='0',
             CARGO_TARGET_DIR=str(work/(mode+'-target')),CP_LIST_ABI=str(work/'abi'))
    if mode=='probe':
        shutil.copyfile('oracle/adapter/facts.rs',src/'lists/facts.rs')
        shutil.copyfile('oracle/probe.rs',src/'lists/probe.rs')
        with (src/'lists.rs').open('a') as f:f.write('\nmod facts;\npub(crate) mod probe;\n')
        with (src/'lists/margin.rs').open('a') as f:f.write(Path('oracle/words.rs').read_text())
        path=src/'inspection.rs'
        marker='    let mut a = Admission::default();'
        assert path.read_text().count(marker)==1
        path.write_text(path.read_text().replace(marker,'    crate::lists::probe::harvest::<SELECT>(p,links,host);\n'+marker))
        traces=work/'traces'
        if traces.exists():shutil.rmtree(traces)
        traces.mkdir()
        env['CP_LIST_VECTORS']=str(traces)
    if mode=='adapter':
        adapt(src,work)
    with (work/(mode+'.log')).open('w') as stream:
        r=subprocess.run(cmd,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    (work/(mode+'.exit')).write_text(str(r.returncode))
    return r.returncode
if __name__=='__main__':
    import sys
    sys.exit(execute(sys.argv[1],Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'lists'))
