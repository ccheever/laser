"""Capture the original incremental solver in a disposable copy and replay K."""
import hashlib,json,os,re,shutil,sys
from pathlib import Path
from collections import Counter
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence,laser,root,run,rust,work
from replay import literal
group=Path('patch')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def instrument(src):
    module=src/'simple_inline.rs'
    module.write_text(module.read_text().replace('mod patch;', 'pub(crate) mod patch;'))
    path=src/'simple_inline/patch.rs'
    text=path.read_text().replace('fn place_items(', 'fn stock_place_items(')
    text=text.replace('    res.map(|id| Ok(FrameAnswer::Layout(id)))', '    println!("published {}",res.is_some() as u8);\n    res.map(|id| Ok(FrameAnswer::Layout(id)))')
    path.write_text(text+'\n'+(oracle/'inputs.rs').read_text()+(oracle/'harvest.rs').read_text())
    path=src/'simple_inline/patch_env.rs'
    text=path.read_text()
    for name in ('rect_fits_in_box','item_eligible','recover_col_w','recover_row_h','col_area_x'):
        assert text.count('fn '+name+'(')==1
        text=text.replace('fn '+name+'(', 'fn stock_'+name+'(')
    assert text.count('Some((h + mb,')==3
    text=text.replace('Some((h + mb,','super::patch::emit(6,&[raw(h),val(mgeo.margin[1][0]),val(mgeo.margin[1][1])],&[raw(h+mb)]); Some((h + mb,')
    path.write_text(text+'\n'+(oracle/'env_inputs.rs').read_text()+(oracle/'env_harvest.rs').read_text())

def compare(abi,flags,src,raw):
    from install import install
    native=work/'libgd_native.rlib'
    (abi/'lib.rs').write_text('pub mod patch;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=patch','-o',native,cwd=rust)
    lib=(src/'lib.rs').read_text().replace('simple_inline::patch::extra();','')
    shutil.copytree(rust/'layout/grid/src',src,dirs_exist_ok=True)
    install(work)
    (src/'lib.rs').write_text(lib)
    path=src/'simple_inline/patch.rs'
    x=path.read_text()
    assert x.count('    res.map(|id| Ok(FrameAnswer::Layout(id)))')==1
    x=x.replace('    res.map(|id| Ok(FrameAnswer::Layout(id)))','    println!("published {}",res.is_some() as u8);\n    res.map(|id| Ok(FrameAnswer::Layout(id)))')
    import traces
    path.write_text(traces.observe(x))
    run('rustc',src/'lib.rs',*flags,'--extern=gd_native='+str(native),'-o',work/'adapter',cwd=rust)
    actual=run(work/'adapter').splitlines()
    actual,evidence["trace_coverage"]=traces.pack(actual,raw)
    expected=[s for s in raw if s.startswith(('published ','snapshot ')) or s=='extra']
    assert len(actual)==len(expected),(len(actual),len(expected))
    for i,(a,b) in enumerate(zip(actual,expected)):
        assert a==b,(i,a[:160],b[:160])
    digest=hashlib.sha256('\n'.join(actual).encode()).hexdigest()
    print('Trial replies and snapshots',len(actual),digest,flush=True)
    return digest

def harvest(abi=None):
    flags=check.harness(True)
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    tests=rust/'layout/grid/tests'
    pre=(tests/'grid_solver.rs').read_text().split('#[test]')[0].replace('use exact_layout_grid::*;', 'use crate::*;')
    test=(tests/'grid_solver/incremental_patch.rs').read_text()
    test+='\n'+(oracle/'transactions.rs').read_text()
    names=re.findall(r'#\[test\]\nfn (\w+)\(',test)
    assert len(names)==4
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod cases {\n'+pre+'\npub mod repairs {\n'+test.replace('#[test]\nfn ', 'pub fn ')+'\n}}\n')
        f.write('fn main(){\n'+''.join('cases::repairs::'+name+'();\n' for name in names)+'println!("extra"); cases::repairs::more(); simple_inline::patch::extra();\n}\n')
    instrument(src)
    run('rustc',src/'lib.rs',*flags,'-o',work/'harvest',cwd=rust)
    raw=run(work/'harvest').splitlines()
    if abi:
        evidence['transactions_sha256']=compare(abi,flags,src,raw)
    raw=[s for s in raw if not s.startswith('snapshot ')]
    calls=Counter(s for s in raw if s.startswith('published '))
    assert calls=={'published 1':41,'published 0':48},calls
    print('Patch trials',calls,flush=True)
    raw=[s for s in raw if not s.startswith('published ')]
    index=raw.index('extra')
    assert index>0
    raw.pop(index)
    rows=list(dict.fromkeys(raw))
    assert all(re.fullmatch(r'\d+\t[0-9a-f]+',row) for row in rows)
    evidence['harvest']=dict(cases=names,trials=calls,calls=index,extra=len(raw)-index,distinct=len(rows),
        kinds=Counter(r.split('\t')[0] for r in rows))
    vectors.write_text('\n'.join(rows)+'\n')
    print('Patch rows',evidence['harvest'],flush=True)
    return rows

def source():
    return groups.patch_source()

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'patch.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'libpatch.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for f in ['libpatch.a','patch.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    cases={}
    for row in rows:
        op,raw=row.split('\t')
        cases.setdefault(op,[]).append('\tif gd_patch_replay('+literal(raw)+')!=1: return false')
    tests={}
    for op,lines in cases.items():
        tests[op]=[f'pub fn test_gd_patch_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+20])+'\n\treturn true\n' for i in range(0,len(lines),20)]
    traces=(oracle/'traces.tsv').read_text().splitlines()
    tests['7']=[f'pub fn test_gd_patch_trial_{i}() -> bool:\n\tfacets fuel\n\treturn gd_patch_trace('+literal(raw)+')==1\n' for i,raw in enumerate(traces)]
    return tests

def check_rows(rows):
    src=work/'replay.lsrk'
    tests=replay(rows)
    helper=(oracle/'replay.lsrk').read_text()+'\n'+(oracle/'trace.lsrk').read_text()
    src.write_text(source()+'\n'+helper+'\n'.join(s for items in tests.values() for s in items))
    result=json.loads(run(laser,'test',src,'--json'))
    print(result,flush=True)
    assert result['ok'] and result['passed']==sum(map(len,tests.values()))+helper.count('pub fn test_gd_')
    return result,tests,helper

def main():
    mode=sys.argv[1:]
    if mode==['harvest']: return harvest()
    if mode==['replay']:
        check_rows(vectors.read_text().splitlines())
        return
    abi=build()
    if mode==['build']: return
    if mode==['compare']: return harvest(abi)
    if mode==['bench']:
        from measure import benchmark
        return benchmark(abi)
    assert not mode,mode
    rows=harvest(abi)
    res,tests,helper=check_rows(rows)
    src=work/'portable.lsrk'
    prod=source()
    src.write_text(prod+'\n'+helper)
    wasm=work/'patch.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','--wasm-ld-arg=-zstack-size=262144','-o',wasm)
    count,guards=map(int,run('node',oracle/'wasm.js',wasm).split())
    assert guards==helper.count('pub fn test_gd_patch_')
    assert count==len(rows)+len(tests["7"])
    evidence["trace_coverage"]["sha256"]=hashlib.sha256((oracle/"traces.tsv").read_bytes()).hexdigest()
    rejected=[]
    for row in (oracle/'mutations.tsv').read_text().splitlines():
        op,old,new=row.split('\t')
        assert prod.count(old)==1,row
        src.write_text(prod.replace(old,new)+'\n'+helper+'\n'.join(tests[op]))
        print('Checking',old,flush=True)
        raw=run(laser,'test',src,'--json',reject=True)
        assert json.loads(raw)['failed']>0,row
        rejected.append(row)
    evidence['rung2']=dict(vectors=len(rows),tests=res['passed'],arms=res['arms'],wasm=count,wasm_guards=guards,
        rejected=rejected,vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    evidence['rung3']='See ../evidence.json for the combined overlay'
    (group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
