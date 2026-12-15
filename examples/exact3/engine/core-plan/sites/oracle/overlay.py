import os, shutil, sys
from pathlib import Path

def prepare(rust,work,mode):
    dest=work/'overlay'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('target','.git','node_modules'))
    crate=Path('engine/core-plan')
    src=dest/crate/'src'
    for name in ['lib.rs','inspection.rs','sites.rs','visibility.rs','tags.rs','panels.rs','../build.rs']:
        shutil.copyfile(rust/crate/'src'/name,src/name)
    if mode=='probe':
        (src/'sites_probe').mkdir(exist_ok=True)
        shutil.copyfile('oracle/probe.rs',src/'sites_probe/mod.rs')
        shutil.copyfile('oracle/adapter/facts.rs',src/'sites_probe/facts.rs')
        with (src/'lib.rs').open('a') as f: f.write('\nmod sites_probe;\n')
        # Wrappers only expose private functions to this sibling observer.
        with (src/'sites.rs').open('a') as f: f.write('''
pub(super) fn observed_height(p:&Plan,n:&exact_plan::NodesRow,port:bool)->Option<f64> {
    frame_height(p,n,port)
}
pub(super) fn observed_right(p:&Plan,id:NodesId,ltr:&mut Option<bool>)->bool {
    scrolls_right(p,id,ltr)
}
''')
        with (src/'tags.rs').open('a') as f: f.write('''
pub(super) fn observed_tag(p:&Plan,n:&NodesRow)->Option<BindingsRow> { tags(p,n).next() }
''')
        entry=src/'inspection.rs'
        point='    let mut a = Admission::default();'
        assert entry.read_text().count(point)==1
        entry.write_text(entry.read_text().replace(point,'    crate::sites_probe::harvest(p);\n'+point))
    if mode=='adapter':
        (src/'sites_abi').mkdir(exist_ok=True)
        for name in ['mod','facts']:
            shutil.copyfile('oracle/adapter/'+name+'.rs',src/'sites_abi'/(name+'.rs'))
        for name in ['panels','sites','visibility','tags']:
            shutil.copyfile('oracle/adapter/'+name+'.rs',src/(name+'.rs'))
        with (src/'lib.rs').open('a') as f: f.write('\nmod sites_abi;\n')
        build=src.parent/'build.rs'
        build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("SITES_ABI"));
    println!("cargo:rustc-link-lib=static=cpsites");
    println!("cargo:rerun-if-changed={}/libcpsites.a",env!("SITES_ABI"));
    std::fs::copy(concat!(env!("SITES_ABI"),"/audited.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("query.rs")).unwrap();'''))
    if mode in ("probe","adapter"):
        from instrument import instrument
        instrument(src,work,mode)
        if mode=="adapter":
            from instrument import generated
            generated(src,rust/crate/"src")
            shutil.copyfile('oracle/committed.rs',src/'sites_committed.rs')
            shutil.copyfile('oracle/sample.hex',src/'sample.hex')
            with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod sites_committed;\n')
    return dest

if __name__=='__main__':
    prepare(Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'sites',sys.argv[1])
