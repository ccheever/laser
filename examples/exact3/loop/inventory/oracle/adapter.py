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
    body=path.read_text()
    body=body[:body.index("        let end = rest.iter")] + P('oracle/adapter/batch.rs').read_text() + body[body.index("        input\n            .bytes"): ]
    body=body[:body.index("pub(crate) fn stat_changes")] + P('oracle/adapter/tree.rs').read_text() + body[body.index("// Keep unchanged"):]
    body=body[:body.index("        let (header, name)")] + """        let mut row=[0;5];
        let tag=crate::inventory::lo_inventory_tree_entry(entry.as_bytes(),&mut row).unwrap();
        if tag==1 {return Err("invalid tree entry".into())}
        let header=&entry[..row[0] as usize];
        let name=&entry[row[0] as usize+1..];
        let oid=&entry[row[1] as usize..(row[1]+row[2]) as usize];
        if tag!=0 {
""" + body[body.index("            return Err(format!(\"{name}: gate inputs"):]
    body=body.replace('fields[0] == "120000"', 'row[4]!=0').replace('fields[0] == "100755"', 'row[3]!=0').replace('fields[2].to_string()', 'oid.to_string()')
    body=body.replace('!inputs.contains_key(relative)\n                && !inputs.keys().any(|p| p.starts_with(&format!("{relative}/")))','!inputs.keys().any(|p| crate::inventory::lo_inventory_tracked(p.as_bytes(),relative.as_bytes()).unwrap())')
    body=body.replace('if input.executable { 0o755 } else { 0o644 }','crate::inventory::lo_inventory_snapshot(false,false,true,false,false,true,input.executable).unwrap()')
    path.write_text(body)
    path=src/'work.rs'
    body=path.read_text().replace('std::collections::BTreeMap<String, String>','(Vec<u64>,Vec<u8>)')
    body=body[:body.index('    pub(crate) fn listing(')]+P('oracle/adapter/work.rs').read_text()+body[body.index('    pub(crate) fn capture('):]
    body=body.replace('''if args.first() == Some(&"git") {
            self.add(|c| c.git_subprocesses += 1);
        }''','''let mut words=[0;12];
        assert!(crate::inventory::lo_inventory_capture(args.first().unwrap_or(&"").as_bytes(),&mut words,cfg!(debug_assertions)).unwrap());
        self.add(|c| c.git_subprocesses+=words[3]);''')
    path.write_text(body)

    lib.write_text(lib.read_text()+P('oracle/adapter/contract.rs').read_text())
    entries=sorted(set(re.findall(r'lo_inventory_\w+', ''.join((src/(p+'.rs')).read_text() for p in ['lock','tree','lib','work','lockfiles']))))
    for entry in entries:
        pattern=r'(pub fn '+entry+r'\(.*?\{)'
        bindings,n=re.subn(pattern,r'\1'+f'\n    if std::env::var("LO_BYPASS").as_deref()==Ok("{entry}") {{ panic!("disabled {entry}"); }}',bindings)
        assert n==1,entry
    (src/'inventory.rs').write_text(bindings)
    return entries

def exercise(run,tree,overlay,work,stage,cargo):
    results={}
    for kind in ['original','adapted']:
        base=tree if kind=='original' else overlay(kind)
        if kind=='adapted': entries=install(base,stage)
        results[kind]={}
        for tests in [['--lib','--','tests::lock::','tests::work_law::'],['--test','lockfiles','--']]:
            cmd=cargo+tests+['--test-threads=2']
            log=run(cmd,base,CARGO_TARGET_DIR=str(work/kind/'target'),LO_LIB=str(stage))
            names=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
            assert names and len(names)==int(re.search(r'test result: ok\. (\d+) passed',log)[1]), log
            if kind=='adapted' and '--lib' in tests:
                binary=base/re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
                args=[binary,'--exact','inventory_contract']
                assert '1 passed' in run(args,base)
                for entry in entries:
                    output=run(args,base,True,LO_BYPASS=entry)
                    assert 'disabled '+entry in output and '1 failed' in output,entry
            results[kind][' '.join(cmd)]=sorted(names)
            print(kind,len(names),flush=True)
    assert results['original']==results['adapted']
    results['contract']='inventory_contract'
    results['bypasses']=entries
    return results
