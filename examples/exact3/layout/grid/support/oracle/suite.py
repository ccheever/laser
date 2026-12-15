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
        for path in ['adapter/inputs.rs','harvest.rs']:
            out.write('\n'+(oracle/path).read_text())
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
    if 'GRID_STAGE' in os.environ:
        for f in ['libsupport.a','support.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    tests={}
    for row in rows:
        op,raw=row.split('\t')
        tests.setdefault(op,[]).append('\tif gd_support_replay('+literal(raw)+')!=1: return false')
    chunks={}
    for op,lines in tests.items():
        chunks[op]=[]
        for i in range(0,len(lines),24):
            chunks[op].append(f'pub fn test_gd_support_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+24])+'\n\treturn true\n')
    return chunks

def check_rows(rows):
    chunks=replay(rows)
    src=work/'replay.lsrk'
    helper=(oracle/'replay.lsrk').read_text()
    base=source()+'\n'+helper
    src.write_text(base+'\n'.join(s for tests in chunks.values() for s in tests))
    res=json.loads(run(laser,'test',src,'--json'))
    print(res,flush=True)
    assert res['ok'] and res['passed']==sum(map(len,chunks.values()))
    return res,chunks,helper

def main():
    mode=sys.argv[1:]
    if mode==['harvest']: return harvest()
    if mode==['replay']:
        check_rows(vectors.read_text().splitlines())
        return
    abi=build()
    if mode==['build']: return
    rows=harvest()
    res,chunks,helper=check_rows(rows)

    wasm=work/'support.wasm'
    src=work/'portable.lsrk'
    prod=source()
    src.write_text(prod+'\n'+helper)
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
