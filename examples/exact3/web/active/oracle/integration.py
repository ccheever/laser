import os, re, shutil
from pathlib import Path

D=Path(os.environ["TMPDIR"])
root=Path(os.environ["RUST_TREE"])
tree=D/"tree"
web=tree/"web"
src=web/"src"

def reset():
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for file in ['Cargo.toml','build.rs','src/auth.rs','src/active.rs','src/live_replies.rs','src/lib.rs']:
        original=(root/'web'/file).read_bytes()
        if (web/file).read_bytes()!=original:
            (web/file).write_bytes(original)
    for path in ['src/auth_tests.rs','tests/account_admission.rs','tests/reply_mount.rs','tests/request_retirement_1247.rs']:
        assert (web/path).read_bytes()==(root/'web'/path).read_bytes()

def harvest(run,record):
    reset()
    os.environ['ACTIVE_VECTORS']=str(D/'web.tsv')
    with (src/'auth.rs').open('a') as f:
        f.write(Path('oracle/harvest.rs').read_text())
    result=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_active_vectors',cwd=tree)
    assert '1 passed' in result
    file=Path('oracle/web.tsv')
    answers=(D/'web.tsv').read_bytes()
    if record: file.write_bytes(answers)
    assert file.read_bytes()==answers
    return len(answers.splitlines())

def install(run):
    reset()
    os.environ.update(ACTIVE_BINDINGS=str(D/'publication.rs'), ACTIVE_DIR=str(D))
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name','active_bindings','-O',
        'oracle/adapter/lib.rs','-L',D,'-lstatic=publication','-o',D/'libactive_bindings.rlib')
    (web/'Cargo.toml').write_text((web/'Cargo.toml').read_text().replace('[package]','[package]\nbuild = "active_build.rs"'))
    (web/'active_build.rs').write_text('''fn main(){
    let d=std::path::Path::new(env!("ACTIVE_DIR"));
    println!("cargo:rustc-link-search={}",d.display());
    for file in ["libactive_bindings.rlib","webactive.wasm"] {
        println!("cargo:rerun-if-changed={}",d.join(file).display());
    }
    let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::copy(d.join("webactive.wasm"),out.join("reader.wasm")).unwrap();
}
''')
    for name in ['auth.rs','live_replies.rs']:
        p=Path('oracle/adapter')/name
        if p.exists(): shutil.copyfile(p,src/name)

def tests(run,full=False):
    install(run)
    os.environ.update(EXACT_REPLY_MOUNT_ORIGIN='https://active.example',EXACT_REPLY_MOUNT_DIR=str(D/'matrix'))
    result={}
    def suite(label,package,*args):
        out=run('cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args,cwd=tree)
        totals=[sum(int(n) for n in re.findall(r'(\d+) '+kind,out)) for kind in ['passed','failed','ignored']]
        assert totals[0]>0 and totals[1]==0
        print(label,totals,flush=True)
        result[label]=dict(zip(('passed','failed','ignored'),totals))
    suite('auth','exact-static-web','--lib','auth::tests')
    suite('assigned','exact-static-web','--test','account_admission','--test','reply_mount','--test','request_retirement_1247','--','--include-ignored')
    if full:
        suite('dependent','exact-web-routes-check')
        suite('web','exact-static-web')
    return result
