"""Pair each Rust entry with a direct call to the original body as a bypass."""
from pathlib import Path
import os, subprocess, re

def probe(work,tree):
    # Use the same observable providers as the entry oracle. The adapter
    # only needs a synthetic tag decoder because the stubs have no SDK types.
    driver=Path('oracle/entries.rs').read_text().replace('mod products {','mod reference {')
    adapter=Path('oracle/adapter/products.rs').read_text()
    decoder=driver[driver.index('let tag = match action'):driver.index('    let flags = tag')]
    adapter=adapter[:adapter.index('    match action {')]+'    '+decoder.replace('match action','match *action')+'    tag\n}\n'+adapter[adapter.index('fn finish('):]
    # Route one entry back to the exact Rust module under a test-only switch.
    entries=['build','build_app','build_app_from','build_image_field_probe','build_resident',
             'build_resident_from','compile_app','compile_app_from','app_product','app_product_at','product_directory']
    from adapter.controls import instrument, check_altered
    api=[name for name in re.findall(r'pub(?:\(super\))? fn (\w+)\(',adapter) if name not in ['bytes','default_app','tag']]
    if set(api)!=set(entries): raise ValueError(('unprobed adapter entry',api))
    instrument(work,api)
    adapter=adapter.replace('/abi/products.rs','/probe_bindings.rs')
    for name in api:
        match=re.search(r'pub(?:\(super\))? fn '+name+r'\((.*?)\) -> [^{]+\{',adapter,re.S)
        if not match: raise ValueError(name)
        args=re.findall(r'(?:^|,)\s*(\w+)\s*:',match[1])
        call='reference::'+name+'('+','.join(args)+')'
        body='\nif std::env::var("BYPASS").as_deref()==Ok("'+name+'") { return '+call+'; }\n'
        adapter=adapter[:match.end()]+body+adapter[match.end():]
    driver=driver.replace('fn main() {','mod products {\n'+adapter+'\n}\nfn main() {')
    driver=driver.replace('let result = match entry {','if entry==10 { println!("{}", product_directory(app).display()); return; }\n    let result = match entry {')
    driver=driver.replace('fn root() -> PathBuf {', r'''fn root() -> PathBuf {
    assert!(std::env::var_os("DENY_ROOT").is_none(), "unexpected workspace lookup");''')
    driver=driver.replace('if entry==10 {', r'''if entry==11 {
        use std::os::unix::ffi::OsStrExt;
        use std::io::Write;
        std::io::stdout().write_all(product_directory(app).as_os_str().as_bytes()).unwrap();
        return;
    }
    if entry==10 {''')
    (work/'probe.rs').write_text(driver)
    env=dict(os.environ,PRODUCTS_LIB=str(work),RUST_TREE=str(tree),
        EXACT_HOURLY_PRODUCTS='/private',EXACT_HOURLY_SHARED_PRODUCTS='')
    env.pop('BYPASS',None)
    env.pop('ALTER_RETURN',None)
    env.pop('DENY_ROOT',None)
    subprocess.run(['rustc','--edition=2021','probe.rs','-L','.','-lstatic=products'],cwd=work,env=env,check=True)
    rows=[line.split('\t') for line in Path('oracle/entries.tsv').read_text().splitlines()]
    rows.append(['10','0','0','hello','/private/hello'])
    trace=work/'probe.calls'
    refused=[]
    altered=[]
    for row in rows:
        name=entries[int(row[0])]
        for bypass in ([False,True] if name not in refused else [False]):
            trace.unlink(missing_ok=True)
            child=dict(env,PRODUCTS_TRACE=str(trace))
            if bypass: child['BYPASS']=name
            result=subprocess.check_output(['./probe',*row[:4]],env=child,cwd=work,text=True)
            assert result=='\t'.join(row[4:])+'\n',(row,result)
            calls=trace.read_text().splitlines() if trace.exists() else []
            if bypass:
                if 'at_'+name in calls: raise ValueError('bypass accepted '+name)
                refused.append(name)
            elif 'at_'+name not in calls:
                raise ValueError('K missing '+name)
            elif name not in altered:
                check_altered(work,['./probe',*row[:4]],child,name,result,trace)
                altered.append(name)
    assert refused==altered==entries
    paths=Path('oracle/paths.tsv').read_text().splitlines()
    denied=0
    for line in paths:
        app,names,private,want,present=line.split('\t')
        expected=bytes.fromhex(want)
        child=dict(env,EXACT_HOURLY_SHARED_PRODUCTS=os.fsdecode(bytes.fromhex(names)))
        if present=='1':
            child['EXACT_HOURLY_PRODUCTS']=os.fsdecode(bytes.fromhex(private))
        else:
            child.pop('EXACT_HOURLY_PRODUCTS',None)
        # All private roots in this corpus are distinct from the reference root.
        if not expected.startswith(b'/root/target/skelios/'):
            child['DENY_ROOT']='1'
            denied+=1
        got=subprocess.check_output(['./probe','11','0','0',bytes.fromhex(app)],env=child,cwd=work)
        assert got==expected,(line,got)
    assert 0<denied<len(paths)
    return dict(rows=len(rows),bypasses_refused=refused,altered_returns_detected=altered,path_trials=len(paths),root_forbidden=denied)
