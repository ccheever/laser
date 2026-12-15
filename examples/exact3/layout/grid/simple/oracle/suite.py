"""Capture the original cold grid calls in a disposable copy and replay K."""
import hashlib,json,os,re,shutil,sys
from pathlib import Path
from collections import Counter
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence,laser,root,run,rust,work
from replay import literal
group=Path('simple')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def instrument(src):
    path=src/'simple_inline.rs'
    x=path.read_text()
    first='    if ctx.provisional.is_some() || !cold.has_builtin(Solver::Grid) || cold.is_declined(ctx.node) {'
    assert x.count(first)==1
    x=x.replace(first,"""    let gate=[ctx.provisional.is_some() as i64,cold.has_builtin(Solver::Grid) as i64,cold.is_declined(ctx.node) as i64];
"""+first+"""
        emit(2,&gate,&[0]);""").replace("    let (QuestionKind::Layout(sp)", "    emit(2,&gate,&[1]);\n    let (QuestionKind::Layout(sp)")
    old='        let (row, col_start, col_end) = match place {'
    assert x.count(old)==1
    x=x.replace(old,"""        let (tag,c0,span) = match &place {
            ColPlace::Auto(n) => (0,0,*n),
            ColPlace::Definite(a,b) => (1,*a,*b-*a),
        };
        let before=[cur_row as i64,cur_col as i64,ncols as i64,tag,c0 as i64,span as i64];
"""+old)
    old='        max_row = max_row.max(row);'
    assert x.count(old)==1
    x=x.replace(old,'        emit(1,&before,&[cur_row as i64,cur_col as i64,row as i64,col_start as i64,col_end as i64]);\n'+old)
    x=x.replace('    res\n}', '    println!("decision {} {}",matches!(res,Some(Ok(_))) as u8,budget.remaining);\n    res\n}',1)
    path.write_text(x+'\n'+(oracle/'harvest.rs').read_text())

def compare(abi,flags,src,rows):
    from install import install
    native=work/'libgd_native.rlib'
    (abi/'lib.rs').write_text('pub mod simple;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=simple','-o',native,cwd=rust)
    install(work)
    path=src/'simple_inline.rs'
    import traces
    body=traces.instrument(path.read_text())
    old='    result\n}'
    assert body.count(old)==1
    path.write_text(body.replace(old,'    println!("decision {} {}",matches!(result,Some(Ok(_))) as u8,budget.remaining);\n'+old))
    run('rustc',src/'lib.rs',*flags,'--extern=gd_native='+str(native),'-o',work/'adapter',cwd=rust)
    actual=run(work/'adapter').splitlines()
    expected=[s for s in rows if not s.startswith('gdrow ')]
    actual,evidence['trace_coverage']=traces.pack(actual,expected)
    for i,(a,b) in enumerate(zip(actual,expected)):
        assert a==b,(i,a[:220],b[:220])
    assert len(actual)==len(expected),(len(actual),len(expected))
    calls=Counter(s.split()[1] for s in actual if s.startswith('decision '))
    assert calls['1'] and calls['0']
    evidence['adapter_rows']=dict(decisions=calls,snapshots=sum(x.startswith('snapshot ') for x in actual))
    evidence['transactions_sha256']=hashlib.sha256('\n'.join(actual).encode()).hexdigest()
    print('Cold adapter',evidence['adapter_rows'],flush=True)

def harvest(abi=None):
    flags=check.harness(True)
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    tests=rust/'layout/grid/tests'
    pre=(tests/'grid_solver.rs').read_text().split('#[test]')[0].replace('use exact_layout_grid::*;', 'use crate::*;')
    test=(tests/'grid_solver/incremental_patch.rs').read_text()
    test+='\n'+Path('patch/oracle/transactions.rs').read_text()+'\n'+(oracle/'cases.rs').read_text()
    names=re.findall(r'#\[test\]\nfn (\w+)\(',test)
    assert len(names)==4
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod cases {\n'+pre+'\npub mod repairs {\n'+test.replace('#[test]\nfn ', 'pub fn ')+'\n}}\n')
        f.write('fn main(){\n'+''.join('cases::repairs::'+name+'();\n' for name in names)+'println!("extra"); cases::repairs::more(); cases::repairs::sparse_cases(); cases::repairs::varying_tracks();\n}\n')
    instrument(src)
    run('rustc',src/'lib.rs',*flags,'-o',work/'harvest',cwd=rust)
    raw=run(work/'harvest').splitlines()
    if abi: compare(abi,flags,src,raw)
    rows=raw
    rows=[s[6:] if s.startswith('gdrow ') else s for s in rows if s=='extra' or s.startswith('gdrow ')]
    index=rows.index('extra')
    assert index>0
    rows.pop(index)
    extra=len(rows)-index
    rows=list(dict.fromkeys(rows))
    assert all(re.fullmatch(r'\d+\t[0-9a-f]+',row) for row in rows)
    evidence['harvest']=dict(cases=names,calls=index,extra=extra,distinct=len(rows),
        kinds=Counter(r.split('\t')[0] for r in rows))
    vectors.write_text('\n'.join(rows)+'\n')
    print('Simple rows',index,extra,len(rows),evidence['harvest']['kinds'],flush=True)
    return rows

def source():
    deps='\n'.join(Path(f).read_text() for f in ['vendor/layout/api/shared.lsrk','vendor/layout/unit/types.lsrk','vendor/layout/unit/lib.lsrk'])
    return deps.replace('@export_abi\n','')+'\n'+'\n'.join(f.read_text() for f in groups.sources([group]))

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'simple.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'libsimple.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for f in ['libsimple.a','simple.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    cases={}
    for row in rows:
        op,raw=row.split('\t')
        cases.setdefault(op,[]).append('\tif gd_simple_replay('+literal(raw)+')!=1: return false')
    tests={}
    for op,lines in cases.items():
        tests[op]=[f'pub fn test_gd_simple_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+20])+'\n\treturn true\n' for i in range(0,len(lines),20)]
    traces=(oracle/'traces.tsv').read_text().splitlines()
    tests['7']=[f'pub fn test_gd_simple_trial_{i}() -> bool:\n\tfacets fuel\n\treturn gd_simple_trace('+literal(raw)+')==1\n' for i,raw in enumerate(traces)]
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
    wasm=work/'simple.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    count,guards=map(int,run('node',oracle/'wasm.js',wasm).split())
    assert guards==helper.count('pub fn test_gd_simple_')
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
