"""Record grid_lanes calls, then replay each distinct input against Laser K."""
import hashlib, json, os, re, shutil, sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence, laser, root, run, rust, work
from replay import literal
from scenarios import traces
group=Path('lanes')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def harvest():
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    test=(rust/'layout/grid/tests/grid_lanes.rs').read_text().replace('use exact_layout_grid::*;', 'use crate::*;')
    names=re.findall(r'#\[test\]\nfn (\w+)\(',test)
    assert len(names)==8
    with (src/'lib.rs').open('a') as out:
        out.write('\nmod cases {\n'+test.replace('#[test]\nfn ', 'pub fn ')+'\n}\n')
        out.write('fn main(){\n'+''.join('cases::'+name+'();\n' for name in names)+'lanes::edges();\n}\n')
    lanes=src/'lanes.rs'
    text=lanes.read_text()
    for name in ('pick_lane','resolve_lane_span'):
        text=text.replace('fn '+name+'(', 'fn stock_'+name+'(')
    lanes.write_text(text+'\n'+(oracle/'harvest.rs').read_text())
    exe=work/'harvest'
    run('rustc',src/'lib.rs',*flags,'-o',exe,cwd=rust)
    raw=run(exe).splitlines()
    rows=list(dict.fromkeys(raw))
    assert all(re.fullmatch(r'\d+\t[0-9a-f]+',row) for row in rows)
    evidence['harvest']=dict(cases=names,calls=len(raw),distinct=len(rows))
    vectors.write_text('\n'.join(rows)+'\n')
    print('Lane rows',len(rows),'of',len(raw),flush=True)
    return rows

def source():
    return groups.production([Path('geometry'),Path('place'),group],groups.schema.read_text(),distribution=False)

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'lanes.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'liblanes.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    owner=work/'waterfall.lsrk'
    owner.write_text(source().replace('@export_abi\n','').replace('pub fn ','fn ')+'\n'+(group/'owner.lsrk').read_text())
    result=json.loads(run(laser,'build',owner,'--owner','GdWaterfall','--lean','--release','--emit-abi',abi,'--static-lib',abi/'libwaterfall.a','--json'))
    assert result['owner']=='GdWaterfall' and result['verification_mode']=='lean4'
    sites=result['lean_ir']
    evidence['rung1']['waterfall']=dict(approved=sites['approved'],residual=sites['total']-sites['approved'],
        source_sha256=hashlib.sha256(owner.read_bytes()).hexdigest())
    if "GRID_STAGE" in os.environ:
        for f in ["liblanes.a","lanes.rs","libwaterfall.a","waterfall.rs"]:
            shutil.copyfile(abi/f,Path(os.environ["GRID_STAGE"])/f)
    return abi

def replay(rows):
    tests={}
    for row in rows:
        op,raw=row.split('\t')
        fn='gd_lanes_replay'
        tests.setdefault(op,[]).append('\tif '+fn+'('+literal(raw)+')!=1: return false')
    chunks={}
    for op,lines in tests.items():
        chunks[op]=[]
        for i in range(0,len(lines),24):
            chunks[op].append(f'pub fn test_gd_lanes_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+24])+'\n\treturn true\n')
    return chunks

def check_rows(rows):
    chunks=replay(rows)
    src=work/'replay.lsrk'
    helper=(oracle/'replay.lsrk').read_text()+'\n'+(oracle/'phase.lsrk').read_text()
    chunks['3']=[f'pub fn test_gd_waterfall_{i}() -> bool:\n\tfacets fuel\n\treturn gd_waterfall_trace('+literal(raw)+')\n' for i,raw in enumerate(traces())]
    base=source()+'\n'+helper
    src.write_text(base+'\n'.join(s for tests in chunks.values() for s in tests))
    res=json.loads(run(laser,'test',src,'--json'))
    print(res,flush=True)
    assert res['ok'] and res['passed']==sum(map(len,chunks.values()))+helper.count('pub fn test_gd_')
    return res,chunks,helper

def benchmark(abi):
    from bench import measure
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    with (src/'lib.rs').open('a') as out:
        out.write('\nfn main(){ lanes::benchmark(); }\n')
    with (src/'lanes.rs').open('a') as out:
        out.write('\nmod candidate { use super::*;\n')
        out.write((oracle/'adapter/pick.rs').read_text())
        out.write('}\n'+(oracle/'bench.rs').read_text())
    (abi/'lib.rs').write_text('pub mod lanes;\n')
    lib=work/'libgd_native.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name=gd_native','--crate-type=rlib',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=lanes','-o',lib,cwd=rust)
    exe=work/'bench'
    run('rustc',src/'lib.rs',*flags,'--extern=gd_native='+str(lib),'-o',exe,cwd=rust)
    os.chdir(root/group)
    measure(run,exe,'waterfall')

def owner_test(abi):
    phases=oracle/'phases.tsv'
    phases.write_text('\n'.join(traces())+'\n')
    shutil.copyfile(oracle/'owner.rs',abi/'owner.rs')
    shutil.copyfile(phases,abi/'phases.tsv')
    exe=work/'owner'
    run('rustc','--edition=2021','-O',abi/'owner.rs','-Lnative='+str(abi),'-lstatic=waterfall','-o',exe,cwd=rust)
    count=int(run(exe))
    assert count==len(list(traces())) and count>0
    return count

def main():
    mode=sys.argv[1:]
    if mode==['harvest']: return harvest()
    if mode==['replay']:
        check_rows(vectors.read_text().splitlines())
        return
    abi=build()
    if mode==['build']: return
    if mode==['owner']: return owner_test(abi)
    if mode==['bench']: return benchmark(abi)
    assert not mode,mode
    evidence['owner_cycles']=owner_test(abi)
    rows=harvest()
    res,chunks,helper=check_rows(rows)

    from arena_replay import run_wasm
    evidence['targets']=dict(arena_tests=run_wasm(run,laser,work,(work/'replay.lsrk').read_text(),'oracle/table.js',res['passed']))
    wasm=work/'lanes.wasm'
    src=work/'portable.lsrk'
    prod=source()
    portable=groups.production([Path('geometry')],groups.schema.read_text(),distribution=False)
    portable+='\n'+(group/'packing.lsrk').read_text()+'\n'+(group/'rules.lsrk').read_text()
    src.write_text(portable+'\n'+(oracle/'replay.lsrk').read_text())
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    count=int(run('node',oracle/'wasm.js',wasm))
    assert count==len(rows)
    rejected=[]
    for row in (oracle/'mutations.tsv').read_text().splitlines():
        op,old,new=row.split('\t')
        assert prod.count(old)==1,row
        src.write_text(prod.replace(old,new)+'\n'+helper+'\n'.join(chunks[op]))
        raw=run(laser,'test',src,'--json',reject=True)
        assert json.loads(raw)['failed']>0,row
        rejected.append(row)
        print('Rejected',old,flush=True)
    evidence['rung2']=dict(vectors=len(rows),tests=res['passed'],arms=res['arms'],wasm=count,
        rejected=rejected,vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    evidence['rung3']='See ../evidence.json for the combined overlay'
    (group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
