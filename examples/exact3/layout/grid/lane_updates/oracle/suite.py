"""Capture the original incremental solver in a disposable copy and replay K."""
import hashlib,json,os,re,shutil,sys
from pathlib import Path
from collections import Counter
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence,laser,root,run,rust,work
from replay import literal
from scenarios import traces
group=Path('lane_updates')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def instrument(text):
    fn=text.index('fn finish_lanes_fragment(')
    first=text.index('    let stack_axis',fn)
    end=text.index('    let frag = Fragment',first)
    row="""    final_row(p.grid_axis,p.grid_inner,p.geom.basis[stack_axis],p.geom.limits[stack_axis],
        p.geom.edges,overflow_contained,overflow_accum,p.geom.definite_block,proved,save_record,
        cold.recording_obs(),&running_pos,total_size,final_overflow,proof);
"""
    helper=(oracle/'harvest.rs').read_text().replace('// STOCK_FINISH',text[first:end])
    text=text[:end]+row+text[end:]
    assert text.count('    if is_rel {')==1 and text.count('    Some(SolvedChild {')==1
    text=text.replace('    if is_rel {','    let mut observed_delta=LayoutPoint::default();\n    if is_rel {')
    text=text.replace('        offset = LayoutPoint {','        observed_delta=delta;\n        offset = LayoutPoint {')
    return text.replace('    Some(SolvedChild {',(oracle/'offset.rs').read_text()+'    Some(SolvedChild {')+'\n'+helper

def harvest():
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    test=(rust/'layout/grid/tests/grid_lanes.rs').read_text().replace('use exact_layout_grid::*;', 'use crate::*;')
    names=re.findall(r'#\[test\]\nfn (\w+)\(',test)
    assert len(names)==8
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod cases {\n'+test.replace('#[test]\nfn ', 'pub fn ')+'\n}\n')
        f.write('fn main(){\n'+''.join('cases::'+name+'();\n' for name in names)+'println!("extra"); lanes::incremental::extra();\n}\n')
    path=src/'lanes/incremental.rs'
    path.write_text(instrument(path.read_text()))
    run('rustc',src/'lib.rs',*flags,'-o',work/'harvest',cwd=rust)
    raw=run(work/'harvest').splitlines()
    index=raw.index('extra')
    assert index>0
    raw.pop(index)
    rows=list(dict.fromkeys(raw))
    assert all(re.fullmatch(r'\d+\t[0-9a-f]+',row) for row in rows)
    evidence['harvest']=dict(cases=names,calls=index,extra=len(raw)-index,distinct=len(rows),
        kinds=Counter(r.split('\t')[0] for r in rows))
    vectors.write_text('\n'.join(rows)+'\n')
    print('Incremental rows',evidence['harvest'],flush=True)
    return rows

def source():
    return groups.update_source()

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'updates.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'libupdates.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for f in ['libupdates.a','updates.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    cases={}
    for row in rows:
        op,raw=row.split('\t')
        cases.setdefault(op,[]).append('\tif gd_updates_replay('+literal(raw)+')!=1: return false')
    tests={}
    for op,lines in cases.items():
        tests[op]=[f'pub fn test_gd_updates_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+20])+'\n\treturn true\n' for i in range(0,len(lines),20)]
    tests['4']=[f'pub fn test_gd_transition_{i}() -> bool:\n\tfacets fuel\n\treturn gd_update_trace('+literal(raw)+')==1\n' for i,raw in enumerate(traces())]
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
    if mode==['traces']:
        check_rows([])
        return
    if mode==['replay']:
        check_rows(vectors.read_text().splitlines())
        return
    abi=build()
    if mode==['build']: return
    if mode==['bench']:
        from measure import benchmark
        return benchmark(abi)
    assert not mode,mode
    rows=harvest()
    res,tests,helper=check_rows(rows)
    src=work/'portable.lsrk'
    prod=source()
    src.write_text(prod+'\n'+helper)
    wasm=work/'updates.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    seq=list(traces())
    (oracle/'traces.tsv').write_text('\n'.join(seq)+'\n')
    evidence['owner_traces']=len(seq)
    count=int(run('node',oracle/'wasm.js',wasm))
    assert count==len(rows)
    rejected=[]
    for row in (oracle/'mutations.tsv').read_text().splitlines():
        op,old,new=row.split('\t')
        assert prod.count(old)==1,row
        src.write_text(prod.replace(old,new)+'\n'+helper+'\n'.join(tests[op]))
        print('Checking',old,flush=True)
        raw=run(laser,'test',src,'--json',reject=True)
        assert json.loads(raw)['failed']>0,row
        rejected.append(row)
    evidence['rung2']=dict(vectors=len(rows),tests=res['passed'],arms=res['arms'],wasm=count,
        rejected=rejected,vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    evidence['rung3']='See ../evidence.json for the combined overlay'
    (group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
