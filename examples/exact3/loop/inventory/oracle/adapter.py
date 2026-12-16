import controls
from pathlib import Path as P
import re, shutil

def replace(path,name,body):
    s=path.read_text()
    i=s.index('{',s.index('fn '+name+'('))
    j=s.index('\n}',i)
    path.write_text(s[:i+1]+'\n'+body+s[j:])

def cache_methods(lib):
    lib.write_text(lib.read_text()+P('oracle/adapter/cache.rs').read_text())
    replace(lib,'write_json','cache_job::<()>(path,2,|_|unreachable!(),|temp|serde_json::to_writer(temp,value).map_err(|e|e.to_string())).map(|_|())')
    replace(lib,"read_json<T: for<'de> Deserialize<'de>>",'cache_job(path,3,|bytes|serde_json::from_slice(bytes).map_err(|e|e.to_string()),|_|unreachable!())')

def install(base,stage):
    src=base/'loop/src'
    controls.stock_api(src)
    build=base/'loop/build.rs'
    build.write_text('''#[cfg(test)]
pub fn implementation_key(root: &std::path::Path) -> String {
    let output = std::process::Command::new(env!("LO_BUILD")).current_dir(root).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim_end().rsplit_once('=').unwrap().1.into()
}
fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("LO_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=inventory");
    let status=std::process::Command::new(std::env::var("LO_BUILD").unwrap()).status().unwrap();
    assert!(status.success());
}
''')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\nmod inventory;\n')
    bindings=(stage/'abi/inventory.rs').read_text()

    shutil.copy('oracle/adapter/lock.rs',src)
    path=src/'lockfiles.rs'
    body=path.read_text()
    path.write_text(body[:body.index('pub(crate) fn check_runs')]+P('oracle/adapter/lockfiles.rs').read_text()+body[body.index('fn command('):])
    cache_methods(lib)
    replace(lib,'table_error','diagnostic(1,file,error.message(),&error.to_string())')
    replace(lib,'under','inventory::lo_inventory_under(path.as_bytes(),directory.as_bytes()).unwrap()')
    replace(lib,'validate_path','''if inventory::lo_inventory_validate(path.as_bytes()).unwrap() { Ok(()) }
    else { Err(diagnostic(0,path,"","")) }''')
    replace(src/'lockfiles.rs','input','crate::inventory::lo_inventory_input(path.as_bytes()).unwrap()')

    path=src/'tree.rs'
    path.write_text(path.read_text().replace('pub(crate) type Inputs = BTreeMap<String, Input>;',P('oracle/adapter/catalog.rs').read_text()))
    path.write_text(path.read_text().split("pub(crate) fn digest<'a>")[0]+P('oracle/adapter/hash.rs').read_text())
    body=path.read_text()
    body=body[:body.index("pub(crate) fn resolve_link(")]+P('oracle/adapter/link.rs').read_text()+body[body.index("pub(crate) fn inventory("):]
    body=body[:body.index("    let mut seen = BTreeSet::new();")]+P('oracle/adapter/prefetch.rs').read_text()+body[body.index("    let bytes = fs::read(output)"):]
    body=body[:body.index("        let end = rest.iter")] + P('oracle/adapter/batch.rs').read_text() + body[body.index("        input\n            .bytes"): ]
    body=body[:body.index("pub(crate) fn stat_changes")] + P('oracle/adapter/tree.rs').read_text() + body[body.index("// Keep unchanged"):]
    body=body[:body.index("    let files = work.listing")] + P('oracle/adapter/walk.rs').read_text() + body[body.index("\n}",body.index("    let files = work.listing")):]
    body=body[:body.index('pub(crate) fn sync_snapshot')]+P('oracle/adapter/snapshot.rs').read_text()+body[body.index('fn lend('):]
    path.write_text(body)
    path=src/'work.rs'
    body=path.read_text().replace('std::collections::BTreeMap<String, String>','(Vec<u64>,Vec<u8>)')
    fields=re.findall(r'pub (\w+): u64,',body)
    assert len(fields)==12
    counters=P('oracle/adapter/counters.rs').read_text().replace('@FIELDS@',','.join(f'{name}={i}' for i,name in enumerate(fields)))
    body=body.replace('counts: std::cell::RefCell<Counts>','counts: std::cell::RefCell<[u64;12]>')
    body=body[:body.index('    pub(crate) fn add(')]+P('oracle/adapter/work.rs').read_text()+body[body.index('    pub(crate) fn capture('):body.index('    #[cfg(debug_assertions)]\n    pub(crate) fn counts(')]+'}\n'+counters
    body=body.replace('''if args.first() == Some(&"git") {
            self.add(|c| c.git_subprocesses += 1);
        }''','''let mut words=[0;12];
        assert!(crate::inventory::lo_inventory_capture(args.first().unwrap_or(&"").as_bytes(),&mut words,cfg!(debug_assertions)).unwrap());
        self.add(|c| c.git_subprocesses+=words[3]);''')
    path.write_text(body)

    shutil.copy('oracle/adapter/selection.rs',src/'work/selection_tests.rs')
    lib.write_text(lib.read_text()+P('oracle/adapter/contract.rs').read_text())
    callers=''.join((src/(p+'.rs')).read_text() for p in ['lock','tree','lib','work','lockfiles'])
    callers+=(src/'work/selection_tests.rs').read_text()
    bindings=controls.instrument(bindings,callers)
    (src/'inventory.rs').write_text(bindings)

def exercise(run,tree,overlay,work,stage,cargo):
    results={'stock_adapter_refused':controls.selection_regression(tree)}
    inventory_counts=[]
    shutil.copy('oracle/adapter/build.rs',stage)
    original_bindings=(stage/'abi/inventory.rs').read_text()
    instrumented=controls.instrument(original_bindings,(stage/'build.rs').read_text(),controls.BUILD)
    (stage/'inventory.rs').write_text(instrumented)
    run(['rustc','--edition=2021','-O','build.rs','-L','.','-lstatic=inventory','-o','inventory_build'],stage)
    (stage/'inventory.rs').write_text(original_bindings)
    builder=stage/'inventory_build'
    for kind in ['original','adapted']:
        base=overlay(kind)
        if kind=='original':
            marker=base/'.manifest-path'
            if not marker.exists() or marker.read_text()!=str(base):
                (base/'loop/src/lib.rs').touch()
                marker.write_text(str(base))
        if kind=='adapted': install(base,stage)
        results[kind]={}
        for tests in [['--lib','--','tests::lock::','tests::work_law::','the_implementation_key_tracks_compiled_inputs'],['--test','lockfiles','--']]:
            cmd=cargo+tests+['--test-threads=2']
            log=run(cmd,base,CARGO_TARGET_DIR=str(work/kind/'target'),LO_LIB=str(stage),LO_BUILD=str(builder))
            names=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
            assert names and len(names)==int(re.search(r'test result: ok\. (\d+) passed',log)[1]), log
            if '--lib' in tests:
                binary=base/re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
                inventory_counts.append(indexed(run,tree,base,binary))
            if kind=='adapted' and '--lib' in tests:
                args=[binary,'--exact','inventory_contract']
                assert '1 passed' in run(args,base)
                refused=controls.controls(run,args,base,controls.LIBRARY)
                results['rust_substitutions']=controls.substitutions(run,args,base,controls.LIBRARY)
            results[kind][' '.join(cmd)]=sorted(names)
            print(kind,len(names),flush=True)
    assert results['original']==results['adapted']
    stock=work/'original/target/debug/build/exact-loop'
    original,=stock.glob('*/out/build_script_build')
    directives=run([original],tree/'loop')
    assert directives==run([builder],tree/'loop')
    import generated
    results['odd_names']=generated.odd_names(run,original,builder,work)
    results['implementation_key']=directives.split('EXACT_LOOP_IMPLEMENTATION=')[1].strip()
    assert inventory_counts[0]==inventory_counts[1]
    results['inventory_counts']=inventory_counts[0]
    results['ignored']='tests::work_law::real_repository_inventory_counts'
    results['contract']='inventory_contract'
    trace=run([builder],tree/'loop',LO_TRACE='1')
    assert set(re.findall(r'visit=(lo_inventory_\w+)',trace))==set(controls.BUILD)
    refused+=controls.controls(run,[builder],tree/'loop',controls.BUILD,False)
    for entry in controls.BUILD:
        assert run([original],tree/'loop',LO_SPOIL=entry)==directives
        results['rust_substitutions'][entry]=['build']
    required=controls.LIBRARY+controls.BUILD
    assert tuple(refused)==required
    assert set(results['rust_substitutions'])==set(required)
    results['required']=required
    results['refused_per_control']=len(refused)
    results['bypasses']=refused
    results['spoiled_after_call']=refused
    return results

def indexed(run,tree,base,binary):
    # The ignored test resolves its root from CARGO_MANIFEST_DIR. Both
    # binaries must see only the exact pinned files, including all dotfiles.
    saved=base.with_name(base.name+'-compiled')
    rel=binary.resolve().relative_to(base)
    base.rename(saved)
    try:
        shutil.copytree(tree,base,symlinks=True,ignore=lambda src,names: ['target','.git'] if P(src)==tree else [])
        run(['git','init','-q'],base)
        run(['git','add','-f','--all'],base)
        case='tests::work_law::real_repository_inventory_counts'
        log=run([saved/rel,'--ignored','--exact',case,'--nocapture'],base)
        assert f'test {case} ... ok' in log and '1 passed' in log, log
        counts=log.split('main real inventory: ')[1].splitlines()[0]
        print(counts,flush=True)
        return counts
    finally:
        if base.exists(): shutil.rmtree(base)
        saved.rename(base)
