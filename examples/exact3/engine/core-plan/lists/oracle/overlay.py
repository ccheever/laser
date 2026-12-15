from pathlib import Path
import shutil,os,subprocess
cmd='cargo test --locked --offline --no-fail-fast -p exact-core-plan -p exact-core-cost -- --test-threads=2'.split()
def execute(mode,rust,work):
    for ext in ('.tsv','.exit'):
        (work/(mode+ext)).unlink(missing_ok=True)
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
        shutil.copyfile('oracle/boundaries.rs',src/'lists/boundaries.rs')
        with (src/'lists/cells.rs').open('a') as f:f.write(Path('oracle/program.rs').read_text())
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
def adapt(src,work):
    import re,ast,json
    for name in ['cells','margin','facts','lists']:
        shutil.copyfile('oracle/adapter/'+name+'.rs',(src if name=='lists' else src/'lists')/(name+'.rs'))
    advice=Path('advice.lsrk').read_text()
    keys=['list.window-slot']+re.findall(r't:b"([^"]+)"',advice.split('pub fn cp_lists_repair_for')[1])
    messages=[ast.literal_eval(m).decode() for m in re.findall(r's:(b".*")\)',advice)]
    assert len(keys)==len(messages)==33
    extent=re.search(r'CP_LISTS_EXTENT:Slice\[u8\]=b(".*")',advice)[1]
    view=re.search(r'CP_LISTS_VIEW:u32=(\d+)',advice)[1]
    (src/'lists/constants.rs').write_text(f"""
pub const EXTENT:&str={extent};
pub const VIEW:u32={view};
const KEYS:[&str;33]={json.dumps(keys)};
const ADVICE:[&str;32]={json.dumps([m[2:] for m in messages[1:]],ensure_ascii=False)};
const ADVICE_BYTES:usize={sum(len(m.encode()) for m in messages)};
""")
    build=src.parent/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CP_LIST_ABI"));
    println!("cargo:rustc-link-lib=static=cplists");
    println!("cargo:rerun-if-changed={}/libcplists.a",env!("CP_LIST_ABI"));
    std::fs::copy(concat!(env!("CP_LIST_ABI"),"/lists.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("lists_ffi.rs")).unwrap();'''))

if __name__=='__main__':
    import sys
    sys.exit(execute(sys.argv[1],Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'lists'))
