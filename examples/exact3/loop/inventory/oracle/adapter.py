from pathlib import Path as P
import re, shutil

def replace(path,name,body):
    s=path.read_text()
    i=s.index('{',s.index('fn '+name+'('))
    j=s.index('\n}',i)
    path.write_text(s[:i+1]+'\n'+body+s[j:])

def install(base,stage):
    src=base/'loop/src'
    build=base/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("LO_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=inventory");
'''))
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\nmod inventory;\n')
    bindings=(stage/'abi/inventory.rs').read_text()
    (src/'inventory.rs').write_text(bindings)
    shutil.copy('oracle/adapter/lock.rs',src)
    path=src/'lockfiles.rs'
    body=path.read_text()
    path.write_text(body[:body.index('pub(crate) fn check_runs')]+P('oracle/adapter/lockfiles.rs').read_text()+body[body.index('fn command('):])
    replace(lib,'under','inventory::lo_inventory_under(path.as_bytes(),directory.as_bytes()).unwrap()')
    replace(lib,'validate_path','''if inventory::lo_inventory_validate(path.as_bytes()).unwrap() { Ok(()) }
    else { Err(format!("path {path:?} must be a nonempty repository-relative path")) }''')
    replace(src/'lockfiles.rs','input','crate::inventory::lo_inventory_input(path.as_bytes()).unwrap()')

    path=src/'tree.rs'
    path.write_text(path.read_text().split("pub(crate) fn digest<'a>")[0]+P('oracle/adapter/hash.rs').read_text())
    path=src/'work.rs'
    body=path.read_text().replace('std::collections::BTreeMap<String, String>','(Vec<u64>,Vec<u8>)')
    body=body[:body.index('    pub(crate) fn listing(')]+P('oracle/adapter/work.rs').read_text()+body[body.index('    pub(crate) fn capture('):]
    body=body.replace('''if args.first() == Some(&"git") {
            self.add(|c| c.git_subprocesses += 1);
        }''','''let mut words=[0;12];
        assert!(crate::inventory::lo_inventory_capture(args.first().unwrap_or(&"").as_bytes(),&mut words,cfg!(debug_assertions)).unwrap());
        self.add(|c| c.git_subprocesses+=words[3]);''')
    path.write_text(body)

def exercise(run,tree,overlay,work,stage,cargo):
    results={}
    for kind in ['original','adapted']:
        base=tree if kind=='original' else overlay(kind)
        if kind=='adapted': install(base,stage)
        results[kind]={}
        for tests in [['--lib','--','tests::lock::','tests::work_law::'],['--test','lockfiles','--']]:
            cmd=cargo+tests+['--test-threads=2']
            log=run(cmd,base,CARGO_TARGET_DIR=str(work/kind/'target'),LO_LIB=str(stage))
            names=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
            assert names and len(names)==int(re.search(r'test result: ok\. (\d+) passed',log)[1]), log
            results[kind][' '.join(cmd)]=sorted(names)
            print(kind,len(names),flush=True)
    assert results['original']==results['adapted']
    return results
