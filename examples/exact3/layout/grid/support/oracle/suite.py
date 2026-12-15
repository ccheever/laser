"""Exercise the actual private cold grid helpers in an isolated crate copy."""
import hashlib, json, os, shutil, sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence, laser, root, run, rust, work
from replay import literal
group=Path('support')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def harvest():
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    with (src/'lib.rs').open('a') as out:
        out.write('\nfn main(){ simple_inline::support::harvest_support(); }\n')
    with (src/'simple_inline/support.rs').open('a') as out:
        for path in ['adapter/inputs.rs','adapter/facts.rs','harvest.rs']:
            out.write('\n'+(oracle/path).read_text())
        original=(rust/'layout/grid/src/simple_inline/support.rs').read_text()
        guards=original[original.index('pub(super) struct PrebuiltGuard'):original.index('pub(crate) fn prepare_grid_frame_for_pool')]
        out.write('\nmod recording { use exact_layout::FragmentId;\n'+guards+(oracle/'guards.rs').read_text()+'\n}\n')
    exe=work/'harvest'
    run('rustc',src/'lib.rs',*flags,'-o',exe,cwd=rust)
    raw=run(exe)
    vectors.write_text(raw)
    print('Support rows',len(raw.splitlines()),flush=True)
    return raw.splitlines()


def source():
    return groups.production([Path('geometry'),group],groups.schema.read_text(),distribution=False)

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'support.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'libsupport.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    owner=work/'holds.lsrk'
    owner.write_text(groups.schema.read_text()+'\n'+(group/'guards.lsrk').read_text()+'\n'+(group/'owner.lsrk').read_text())
    result=json.loads(run(laser,'build',owner,'--owner','GdHolds','--lean','--release','--emit-abi',abi,'--static-lib',abi/'libholds.a','--json'))
    assert result['owner']=='GdHolds' and result['verification_mode']=='lean4'
    sites=result['lean_ir']
    evidence['rung1']['holds']=dict(approved=sites['approved'],residual=sites['total']-sites['approved'],
        source_sha256=hashlib.sha256(owner.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for f in ['libsupport.a','support.rs','libholds.a','holds.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    tests={}
    for row in rows:
        op,raw=row.split('\t')
        fn='gd_guard_replay' if op=='7' else 'gd_support_replay'
        tests.setdefault(op,[]).append('\tif '+fn+'('+literal(raw)+')!=1: return false')
    chunks={}
    for op,lines in tests.items():
        chunks[op]=[]
        for i in range(0,len(lines),24):
            chunks[op].append(f'pub fn test_gd_support_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+24])+'\n\treturn true\n')
    return chunks

def check_rows(rows):
    chunks=replay(rows)
    src=work/'replay.lsrk'
    helper=(oracle/'replay.lsrk').read_text()+'\n'+(oracle/'guard_replay.lsrk').read_text()
    base=source()+'\n'+helper
    src.write_text(base+'\n'.join(s for tests in chunks.values() for s in tests))
    res=json.loads(run(laser,'test',src,'--json'))
    print(res,flush=True)
    assert res['ok'] and res['passed']==sum(map(len,chunks.values()))+helper.count('pub fn test_gd_')
    return res,chunks,helper

def owner_test(abi):
    shutil.copyfile(oracle/'owner.rs',abi/'owner.rs')
    shutil.copyfile(vectors,abi/'vectors.tsv')
    exe=work/'owner'
    run('rustc','--edition=2021','-O',abi/'owner.rs','-Lnative='+str(abi),'-lstatic=holds','-o',exe,cwd=rust)
    count=int(run(exe))
    assert count==sum(r.startswith('7\t') for r in vectors.read_text().splitlines()) and count>0
    print('Support hold traces',count,flush=True)
    return count

def benchmark(abi):
    from bench import measure
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    with (src/'lib.rs').open('a') as out:
        out.write('\nfn main(){ simple_inline::support::benchmark(); }\n')
    with (src/'simple_inline/support.rs').open('a') as out:
        out.write('\nmod candidate { use super::*;\n')
        out.write((oracle/'adapter/inputs.rs').read_text())
        out.write((oracle/'adapter/boxes.rs').read_text().split('fn gd_proof')[0])
        out.write('}\n'+(oracle/'bench.rs').read_text())
    (abi/'lib.rs').write_text('pub mod support;\n')
    lib=work/'libgd_native.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name=gd_native','--crate-type=rlib',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=support','-o',lib,cwd=rust)
    exe=work/'bench'
    run('rustc',src/'lib.rs',*flags,'--extern=gd_native='+str(lib),'-o',exe,cwd=rust)
    os.chdir(root/group)
    measure(run,exe,'columns')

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
    rows=harvest()
    evidence['owner_cycles']=owner_test(abi)
    res,chunks,helper=check_rows(rows)

    from arena_replay import run_wasm
    evidence['targets']=dict(arena_tests=run_wasm(run,laser,work,(work/'replay.lsrk').read_text(),'oracle/table.js',res['passed']))
    wasm=work/'support.wasm'
    src=work/'portable.lsrk'
    prod=source()
    src.write_text(prod.removesuffix((group/'guards.lsrk').read_text())+'\n'+(oracle/'replay.lsrk').read_text())
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    count=int(run('node',oracle/'wasm.js',wasm))
    assert count==sum(not r.startswith('7\t') for r in rows)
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
