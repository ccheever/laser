"""Replay build path and row-raster decisions through the landed providers."""
from pathlib import Path
import os,re,hashlib,json,shutil
from cases import lit
import integration

def collect(tree,env,run):
    ref=tree/'apple/tool'
    original=(ref/'src/build/row_raster.rs').read_text()
    start=original.index('fn row_raster_enabled(')
    body=original[start:original.index('\n}',start)+2]
    names=[]
    for file in ['list','list/flick','list/measurement','pull_to_refresh']:
        text=(ref/'tests'/(file+'.rs')).read_text()
        names+=re.findall(r'build::product_directory\((?:&format!\()?"([^"]+)"',text)
    assert len(names)==5,names
    names=[s.replace('{}','1245') for s in names]
    source=Path('oracle/providers.rs').read_text()+body+f"\nfn directory_inputs()->[&'static str;5]{{{json.dumps(names)}}}\n"
    path=ref/'examples/lists_providers.rs'
    path.parent.mkdir(exist_ok=True)
    path.write_text(source)
    cmd=['cargo','run',*integration.CARGO,'-p','exact-apple-tool','--example','lists_providers']
    results=[]
    for override in [None,'0','1']:
        local=env.copy()
        local.pop('EXACT_APPLE_ROW_RASTER',None)
        if override is not None:
            local.update(EXACT_APPLE_ROW_RASTER=override,EXACT_HOURLY_PRODUCTS='private')
        if override=='1': local['EXACT_HOURLY_SHARED_PRODUCTS']='target/skelios/compile-only\ttarget/skelios/measurement-wrapper'
        results+=list(map(json.loads,run(cmd,cwd=tree,env=local).splitlines()))
    assert len(results)==51
    return results,cmd

def render(row):
    if row[0]=='directory':
        _,name,private,shared,expected=row
        n=len(expected.encode())
        return f'''var d: FixedArray[u8,{n}]=fixed_new()
	let size=at_product_directory(root: b"workspace", name: {lit(name)}, names: {lit(shared)}, private_path: {lit(private or '')}, present: {str(private is not None).lower()}, edit dst: d.as_mut_slice())
	return size=={n} and d.as_slice().eq_at(0,{lit(expected)})'''
    _,fixture,app,value,reports,dev,sim,expected=row
    args=f'reports: {str(reports).lower()}, development: {str(dev).lower()}, simulator: {str(sim).lower()}'
    steps=[f'var stage=at_row_raster_enabled({args}, stage: 0, present: false, data: b"")']
    if reports:
        steps+=['if stage!=2: return false',
                f'stage=at_row_raster_enabled({args}, stage: 1, present: {str(value is not None).lower()}, data: {lit(value or "")})']
        if value is None:
            steps+=['if stage!=3: return false',f'stage=at_row_raster_enabled({args}, stage: 2, present: true, data: {lit(app)})']
    return '\n\t'.join(steps+[f'return stage=={int(expected)}'])

def verify(tree,env,work,run,laser,native,update=False):
    rows,command=collect(tree,env,run)
    path=Path('oracle/providers.jsonl')
    output=''.join(json.dumps(x,ensure_ascii=False)+'\n' for x in rows)
    if update: path.write_text(output)
    assert output==path.read_text()
    dest=work/'providers'
    dest.mkdir(exist_ok=True)
    base=Path('../swift/vendor/base/007')
    for file in base.glob('*.lsrk'):
        assert file.read_bytes()==(Path('../../../base/snapshot/007')/file.name).read_bytes()
        shutil.copyfile(file,dest/file.name)
    assert (base/'text.lsrk').read_bytes()==Path('../products/vendor/base/007/text.lsrk').read_bytes()
    imports='''from "text.lsrk" import base_scalar, base_validate, base_whitespace
from "pull.lsrk" import base_pull
from "json.lsrk" import base_unquote
'''
    swift=Path('../swift/selection.lsrk').read_text().split('@export_abi\npub fn at_worker_engine_enabled(')[0]
    src=imports+Path('../products/directory.lsrk').read_text()+'\n'+swift
    tests=''.join(f'\npub fn test_at_lists_{row[0]}_{i}() -> bool:\n\tfacets fuel\n\t{render(row)}\n' for i,row in enumerate(rows))
    (dest/'providers.lsrk').write_text(src+tests)
    args=[laser,'test','providers.lsrk','--json','--pilot-fuel','200000000']
    r=json.loads(run(args,cwd=dest,env=native))
    assert r['ok'] and r['passed']==len(rows) and r['arms']==['native-o3','native-asan-ubsan','pilot']
    assert [(e['path'],e['status']) for e in r['entries']]==[('providers.lsrk','complete')]
    info=dict(oracle=command,command=['laser',*args[1:]],passed=r['passed'],arms=r['arms'],source=hashlib.sha256(src.encode()).hexdigest())
    print(info,flush=True)
    return info

if __name__=='__main__':
    import check as c
    tree,env=integration.setup(c.rust,c.work)
    info=verify(tree,env,c.work,c.run,c.laser,c.native,c.mode==['harvest'])
    (c.work/'providers.json').write_text(json.dumps(info,indent=2)+'\n')
