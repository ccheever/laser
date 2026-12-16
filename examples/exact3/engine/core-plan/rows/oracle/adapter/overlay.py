from pathlib import Path
import shutil,re,os,subprocess
here=Path(__file__).resolve().parent
crate=Path('engine/core-plan')
cmd='cargo test --locked --offline --no-fail-fast -p exact-core-plan -p exact-engine-origin -- --test-threads=2'.split()

def replace(s,old,new):
    assert old in s,old
    return s.replace(old,new)

def body(s,fn,text):
    pos=s.index('fn '+fn+'(')
    at=s.index('{',pos)
    i=at+1
    depth=1
    while depth:
        depth+=int(s[i]=='{')-int(s[i]=='}')
        i+=1
    return s[:at+1]+'\n'+text+'\n    '+s[i-1:]

def adapt(src):
    from turn import turn,install,remade
    shutil.copyfile(here/'append.rs',src/'append.rs')
    with (src/'append.rs').open('a') as out:out.write((here/'project.rs').read_text())
    for name in ['readers','index','runs']:
        shutil.copyfile(here/(name+'.rs'),src/'rows'/(name+'.rs'))
    with (src/'rows/runs.rs').open('a') as out:out.write((here/'key.rs').read_text())
    f=src/'rows/runs.rs'
    f.write_text(replace(replace(f.read_text(),'&v.key)','&v.key())'),'&v.item,item','&v.item(),item'))
    for path in [src/'rows.rs', *[src/'rows'/(n+'.rs') for n in ('remade','install')]]:
        s=path.read_text()
        # The K interface returns copied positions. Borrow the local copy
        # only for the surrounding expression.
        s=re.sub(r'((?:self\.at|old_at)\.get\((?:[^()]|\([^()]*\))*\))',r'\1.as_ref()',s)
        s=re.sub(r'self\.at\[([^\]]+)\]',r'self.at.indexed(\1)',s)
        if path.name=='rows.rs':
            s=replace(s,'Some((id, &idx))','Some((id, idx))')
            s=replace(s,'self.at.get(id).as_ref()?','self.at.get(id)?')
            for which in ['inner','readers']:
                s=replace(s,f'self.{which}.ids(cell)',f'self.{which}.ids(cell).map(|id| self.kept[self.at.indexed(&id)].identity.as_str())')
            s=replace(s,'-> BTreeMap<usize, BTreeSet<&str>>','-> BTreeMap<usize, BTreeSet<String>>')
            s+='''\n#[allow(dead_code,unused_imports)]
mod storage {include!(concat!(env!("OUT_DIR"),"/store.rs"));}
#[allow(dead_code,unused_imports)]
pub(super) mod abi {include!(concat!(env!("OUT_DIR"),"/rows.rs"));}
'''
        s={'rows.rs':turn,'remade.rs':remade,'install.rs':install}[path.name](s,body,replace)
        from retained import retain
        import batch
        path.write_text(batch.apply(retain(s,path.name,replace),path.name,replace))

def install(rust,work):
    dest=work/'overlay'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('target','.git','node_modules'))
    old=rust/crate
    base=dest/crate
    for name in ['src/state/append.rs','src/state/rows.rs','build.rs']:
        shutil.copyfile(old/name,base/name)
    shutil.copytree(old/'src/state/rows',base/'src/state/rows',dirs_exist_ok=True)
    adapt(base/'src/state')
    build=base/'build.rs'
    build.write_text(replace(build.read_text(),'fn main() {','''fn main() {
    let dir = env!("CP_ROWS_ABI");
    println!("cargo:rustc-link-search=native={dir}");
    for name in ["rowstore","cprows","payload","patch","cohort"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed={dir}/lib{name}.a");
    }
    for name in ["rows.rs","store.rs","payload.rs","patch.rs","cohort.rs"] {
        println!("cargo:rerun-if-changed={dir}/{name}");
        std::fs::copy(std::path::Path::new(dir).join(name),
            std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(name)).unwrap();
    }
'''))
    return dest

def execute(mode,rust,work):
    dest=install(rust,work) if mode=='adapter' else rust
    logs=work/'logs'
    logs.mkdir(exist_ok=True)
    ledger=logs/(mode+'.tsv')
    ledger.unlink(missing_ok=True)
    if mode=='adapter':
        shutil.copytree(work/'abi',work/'frozen',dirs_exist_ok=True)
    env=dict(os.environ,EXACT_CORE_PLAN_CENSUS_OUTPUT=str(ledger),CP_ROWS_ABI=str(work/'frozen'))
    if mode=='adapter':
        env.update(CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(work/'adapted-target'))
    with (logs/(mode+'.log')).open('w') as stream:
        r=subprocess.run(cmd,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    (logs/(mode+'.exit')).write_text(str(r.returncode))
    return r.returncode

if __name__=='__main__':
    import sys
    sys.exit(execute(sys.argv[1],Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'cp_rows'))
