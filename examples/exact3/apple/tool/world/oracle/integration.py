import os, shutil, subprocess, re, json
from pathlib import Path

root=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['TMPDIR']).resolve()
tree=work.parents[1]/'tree' if work.parent.name=='target' and (work.parents[1]/'tree/apple/tool').exists() else work/'tree'
def prepare():
    if tree==root or root in tree.parents: raise ValueError('scratch tree required')
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
    tool=tree/'apple/tool'
    src=tool/'src/build'
    original=root/'apple/tool/src/build'
    for file in ('world.rs','world_target.rs','world_audit.rs'):
        adapter=Path('oracle/adapter')/file
        shutil.copyfile(adapter if adapter.exists() else original/file,src/file)
    if not Path('oracle/adapter/world.rs').exists():
        with (src/'world.rs').open('a') as f: f.write('\n#[path="bridge.rs"]\nmod k;\n')
    shutil.copyfile('oracle/adapter/bridge.rs',src/'bridge.rs')
    shutil.copyfile(work/'abi/world.rs',src/'bindings.rs')
    (tool/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("WORLD_LIB"));
    println!("cargo:rustc-link-lib=static=world");
    println!("cargo:rerun-if-changed={}/libworld.a", env!("WORLD_LIB"));
}''')
    for file in ['world_tests.rs','world_audit_tests.rs','../../tests/plant_life_world.rs']:
        assert (original/file).read_bytes()==(src/file).read_bytes()

def run(name, args):
    cmd=['cargo','test','--offline','--locked',*args,'--','--test-threads=1']
    env=dict(os.environ, WORLD_LIB=str(work),CARGO_PROFILE_DEV_DEBUG='0',CARGO_NET_OFFLINE='true')
    env.pop('CARGO_MANIFEST_DIR',None)
    log=work/(name+'.log')
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    data=log.read_text()
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',data)
    result=dict(command=' '.join(cmd),exit=p.returncode,passed=sum(int(x[0]) for x in counts),failed=sum(int(x[1]) for x in counts),ignored=sum(int(x[2]) for x in counts))
    if p.returncode: result['output']=data[-2400:].replace(str(tree),'$TREE').replace(str(work),'$WORK')
    print(result,flush=True)
    return result
if __name__=='__main__':
    prepare()
    run('world-tests',['-p','exact-apple-tool','--lib','build::world::'])
