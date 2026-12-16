from pathlib import Path as P
import shutil,re,json

def compare(run,base,work,stage,limit=1_000_000):
    examples=base/'loop/examples'
    examples.mkdir(exist_ok=True)
    cache_cases(base,examples)
    tree_cases(base,examples)
    shutil.copy('oracle/selection_cases.rs',examples)
    shutil.copy('oracle/adapter/selection.rs',examples/'selection_adapter.rs')
    lock_cases(base,examples)
    shutil.copy('oracle/generated.rs',examples/'inventory_cases.rs')
    shutil.copy('oracle/adapter/lock.rs',examples/'adapted.rs')
    shutil.copy(stage/'abi/inventory.rs',examples)
    cmd=['cargo','rustc','--locked','--offline','-p','exact-loop','--example','inventory_cases','--',
         '-C','opt-level=3','-L',str(stage),'-lstatic=inventory']
    run(cmd,base,CARGO_TARGET_DIR=str(work/'stock'))
    log=run([work/'stock/debug/examples/inventory_cases',str(limit)],base)
    count,accepted=re.search('compared=(\\d+) accepted=(\\d+)',log).groups()
    tree=dict(zip(("index","blob","entry","stat"),map(int,re.search(r"tree=(\d+) blob=(\d+) entry=(\d+) stat=(\d+)",log).groups())))
    assert all(v==limit for v in tree.values())
    assert int(count)==limit and 0<int(accepted)<int(count)
    listing_count=int(re.search(r"listings=(\d+)",log)[1])
    assert listing_count==limit
    cache=int(re.search(r'cache=(\d+)',log)[1])
    assert cache>0
    selection=json.loads(re.search('selection=(.*)',log)[1])
    assert selection==[limit]*6
    ok,errors=map(int,re.search(r"links=(\d+) errors=(\d+)",log).groups())
    assert ok>0 and errors>0 and ok+errors==limit
    return dict(links=dict(ok=ok,errors=errors),selection=selection,cache=cache,listings=listing_count,command=' '.join(cmd[:-2]+['$K_BUILD',cmd[-1]]),compared=int(count),accepted=int(accepted),tree=tree)

def tree_cases(base,examples):
    original=(base/'loop/src/tree.rs').read_text()
    piece=lambda x,y: original[original.index(x):original.index(y,original.index(x))]
    reference=piece('    let resolved =\n        root.join(name).canonicalize()', '\n}').replace('root.join(name).canonicalize()', 'result')
    code=P('oracle/link_cases.rs').read_text().replace('@REFERENCE@',reference).replace('@ADAPTER@',P('oracle/adapter/link.rs').read_text())
    (examples/'link_cases.rs').write_text(code)
    blob=piece('let end = rest.iter()', '        input\n            .bytes')
    entry=piece('let (header, name) = entry.split_once','        let link = if')
    stat=piece("let (name, tail) = listing.split_once", '        #[cfg(unix)]')
    code=P('oracle/tree_cases.rs').read_text()+'''
struct Stub { oid:String }
fn original_blob(rest:&[u8])->Result<[u32;2],String> {
    let input=Stub{oid:"id".into()};
    '''+blob+'''
    Ok([(end+1) as u32,length as u32])
}
fn original_entry(entry:&str)->Result<(&str,&str,bool,bool),u32> {
    '''+entry.replace('"invalid tree entry"','1u32').split('return Err(')[0]+'''
        return Err(2);
    }
    Ok((name,fields[2],fields[0]=="100755",fields[0]=="120000"))
}
fn original_stat(mut listing:&str,meta:&[u64])->Result<u32,u32> {
    '''+stat.replace('"invalid index stat entry"','1u32').replace('"invalid index stat fields".into()','2u32')+'''
    Ok(if fields.len()==10 && &fields[..9]==meta {0} else {4})
}
'''
    (examples/'tree_cases.rs').write_text(code)

def lock_cases(base,examples):
    original=(base/'loop/src/lockfiles.rs').read_text()
    listing=original[original.index('let paths:'):original.index('if !root.join')]
    result=original[original.index('if let Some(reason)'):original.index('fn command')].rstrip()[:-1]
    adapter=P('oracle/adapter/lockfiles.rs').read_text()
    assembly=adapter[adapter.index('// Convert K'):]
    code=P('oracle/lock_cases.rs').read_text().replace('@LIST@',listing).replace('@RESULT@',result).replace('@ASSEMBLE@',assembly)
    (examples/'lock_cases.rs').write_text(code)
def modes(run,tree,stage):
    source=(tree/'loop/src/work.rs').read_text()
    method=source[source.index('    pub(crate) fn add('):source.index('    pub(crate) fn listing(')]
    (stage/'counters.rs').write_text(P('oracle/counters.rs').read_text().replace('@ADD@',method))
    cases={}
    for debug in ('yes','no'):
        for checked in ('yes','no'):
            cmd=['rustc','--edition=2021','-O','counters.rs','-L','.','-lstatic=inventory',
                 '-Cdebug-assertions='+debug,'-Coverflow-checks='+checked]
            run(cmd,stage)
            d,c,n=run(['./counters'],stage).split()
            assert (d=='true',c=='true')==(debug=='yes',checked=='yes')
            cases[' '.join(cmd)]=int(n)
    return cases

def cache_cases(base,examples):
    import adapter
    text=(base/'loop/src/lib.rs').read_text()
    methods=text[text.index('fn read_json'):text.index('const TABLE_SCHEMA')]
    imports='use std::{path::Path, fs, io::Write}; use serde::{Deserialize,Serialize};\n'
    stock=examples/'stock_cache.rs'
    adapted=examples/'adapted_cache.rs'
    stock.write_text(imports+methods.replace('fn ', 'pub(super) fn '))
    adapted.write_text('use crate::inventory;\n'+stock.read_text())
    adapter.cache_methods(adapted)
    shutil.copy('oracle/cache_cases.rs',examples)

def odd_names(run,stock,builder,work):
    import os,tempfile
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        base=P(tmp)
        (base/'src').mkdir()
        (base/'Cargo.toml').write_bytes(b"manifest")
        count=0
        for raw in [b"\x80",b"\xf0\x9f",b"\xe2\x82Z",b"\xff",b"\xfe",b"\x01",b"\xef\xbf\xbd"]:
            (base/'src'/os.fsdecode(raw)).write_bytes(raw)
            count+=1
        assert run([stock],base)==run([builder],base)
        return count
