from pathlib import Path
import os,sys,re,shutil,subprocess,json,hashlib
here=Path(__file__).resolve().parent
root=here.parents[1]
bodies={
'tabs':'''pub(super) fn single_tab(n:&Node,o:&mut Vec<LowerError>){forward::tab(1,n,o)}
pub(super) fn search_tab(n:&Node,o:&mut Vec<LowerError>){forward::tab(2,n,o)}''',
'navigation_back':'pub(super) fn unnamed(c:&Checked,o:&mut Vec<LowerError>){forward::checked(3,c,o)}',
'nested_header':'pub(super) fn nested_header(n:&[Node],o:&mut Vec<LowerError>){forward::view(4,n,o)}',
'header_bar':'pub(super) fn route_header(n:&[Node],after:&[&Node],o:&mut Vec<LowerError>){assert!(after.is_empty());forward::view(5,n,o)}',
'title':'',
'routeless_header':'pub(super) fn check(c:&Checked,o:&mut Vec<LowerError>){forward::checked(6,c,o)}',
'launch':'''pub(super) fn launch_identity(c:&Component,f:&[FnDecl],o:&mut Vec<LowerError>){forward::launch(7,c,f,o)}
pub(super) fn keep_gated_by_pending(c:&Component,o:&mut Vec<LowerError>){forward::launch(8,c,&[],o)}''',
'screens':'''pub(super) fn screen_by_state(c:&Checked)->Vec<LowerError>{let mut o=vec![];forward::checked(9,c,&mut o);o}
pub(super) use super::forward::idents;''',
'root_replace':'pub(super) fn router(c:&Checked)->Vec<LowerError>{let mut o=vec![];forward::checked(10,c,&mut o);o}'}
def install(lower):
    w=lower/'warnings'
    shutil.copy(here/'project.rs',w)
    ids=set()
    for name,body in bodies.items():
        p=w/(name+'.rs')
        assert '#[test]' not in p.read_text()
        ids.update(re.findall(r'id: "([a-z-]+)"',p.read_text()))
        p.write_text(('use super::*;\n'+body+'\n') if body else '')
    (w/'forward.rs').write_text((here/'forward.rs').read_text()+'\nconst IDS:&[&str]=&'+json.dumps(sorted(ids))+';\n')
    with (lower/'warnings.rs').open('a') as f:f.write('\nmod project; mod forward;\n')
def stage(work,tree):
    # Shadow directories where files are installed. Other workspace inputs are read only.
    ref=work/'overlay'
    ref.mkdir(exist_ok=True)
    for d,private in [('',('contract','Cargo.lock')),('contract',('lower',))]:
        dest=ref/d
        dest.mkdir(exist_ok=True)
        for p in (tree/d).iterdir():
            if p.name in private or p.name in ('.git','target'):continue
            q=dest/p.name
            if not q.is_symlink():q.symlink_to(p,target_is_directory=p.is_dir())
    crate=ref/'contract/lower'
    shutil.copytree(tree/'contract/lower',crate,dirs_exist_ok=True)
    install(crate/'src')
    ffi=crate/'wn_ffi'
    ffi.mkdir(exist_ok=True)
    (ffi/'Cargo.toml').write_text('[package]\nname="wn-ffi"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="nav.rs"\n')
    (ffi/'build.rs').write_text('''fn main(){
        println!("cargo:rerun-if-env-changed=WN_LIB");
        let dir=std::env::var("WN_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=nav");
        println!("cargo:rerun-if-changed={dir}/libnav.a");
    }''')
    shutil.copy(work/'abi/nav.rs',ffi)
    with (crate/'Cargo.toml').open('a') as f:f.write('\n[dependencies.wn-ffi]\npath="wn_ffi"\n')
    lock=(tree/'Cargo.lock').read_text()
    k=lock.index('dependencies = [',lock.index('name = "contract-lower"'))+len('dependencies = [')
    (ref/'Cargo.lock').write_text(lock[:k]+'\n "wn-ffi",'+lock[k:]+'\n[[package]]\nname = "wn-ffi"\nversion = "0.1.0"\n')
    os.environ['WN_LIB']=str(work)
    return ref
def test(work,tree,run):
    ref=stage(work,tree)
    results={}
    for package in ('contract-lower','exact-core-eval'):
        trace=work/(package+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['WN_TRACE']=str(trace)
        log=run(package,'cargo','test','--locked','--offline','-p',package,cwd=ref)
        count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
        calls=trace.read_bytes()
        assert count and calls
        results[package]=dict(tests=count,calls=len(calls),ops=sorted(set(calls)))
    return results
