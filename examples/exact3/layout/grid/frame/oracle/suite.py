"""Capture the original grid frame calls in a disposable copy and replay K."""
import hashlib,json,os,re,shutil,sys
from pathlib import Path
from collections import Counter
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence,laser,root,run,rust,work
from replay import literal
group=Path('frame')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

from instrument import instrument

def harvest(abi=None):
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    raw=(rust/'layout/grid/tests/grid_solver.rs').read_text().split('#[path =')[0]
    tests=raw.replace('use exact_layout_grid::*;', 'use crate::*;')
    cases=re.findall(r'#\[test\]\n(?:#\[ignore[^\n]+\n)?fn (\w+)\(',tests)
    assert len(cases)==raw.count('#[test]') and cases
    body=re.sub(r'#\[test\]\n(?:#\[ignore[^\n]+\n)?fn ', 'pub fn ',tests)
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod cases {\n'+body+'\n}\n')
        f.write('fn main(){\n'+''.join('cases::'+name+'();\n' for name in cases)+'println!("extra");storage_samples();\n}\n')
    instrument(src)
    run('rustc',src/'lib.rs',*flags,'-o',work/'harvest',cwd=rust)
    rows=run(work/'harvest').splitlines()
    rows=[s[6:] if s.startswith('gdrow ') else s for s in rows if s=='extra' or s.startswith('gdrow ')]
    index=rows.index('extra')
    assert index>0
    rows.pop(index)
    extra=len(rows)-index
    rows=list(dict.fromkeys(rows))
    assert all(re.fullmatch(r'\d+\t[0-9a-f]+',row) for row in rows)
    evidence['harvest']=dict(cases=cases,calls=index,extra=extra,distinct=len(rows),
        kinds=Counter(r.split('\t')[0] for r in rows))
    vectors.write_text('\n'.join(rows)+'\n')
    print('Frame rows',index,extra,len(rows),evidence['harvest']['kinds'],flush=True)
    return rows

def source():
    code=groups.production([Path('geometry')],groups.schema.read_text(),distribution=False)
    return code.replace('@export_abi\n','')+'\n'+'\n'.join(p.read_text() for p in groups.sources([group]))

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'frame.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'libframe.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for f in ['libframe.a','frame.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    cases={}
    for row in rows:
        op,raw=row.split('\t')
        cases.setdefault(op,[]).append('\tif gd_frame_replay('+literal(raw)+')!=1: return false')
    tests={}
    for op,lines in cases.items():
        tests[op]=[f'pub fn test_gd_frame_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+20])+'\n\treturn true\n' for i in range(0,len(lines),20)]
    return tests

def check_rows(rows):
    src=work/'replay.lsrk'
    tests=replay(rows)
    helper=(oracle/'replay.lsrk').read_text()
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
    if mode==['bench']:
        from measure import benchmark
        return benchmark(abi)
    assert not mode,mode
    rows=harvest(abi)
    res,tests,helper=check_rows(rows)
    src=work/'portable.lsrk'
    prod=source()
    src.write_text(prod+'\n'+helper)
    wasm=work/'frame.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    count=int(run('node',oracle/'wasm.js',wasm))
    assert count==len(rows)
    rejected=[]
    for row in (oracle/'mutations.tsv').read_text().splitlines():
        op,old,new=row.split('\t')
        assert prod.count(old)==1,row
        src.write_text(prod.replace(old,new)+'\n'+helper+'\n'.join(tests[op][:3]+tests[op][-3:] if len(tests[op])>6 else tests[op]))
        print('Checking',old,flush=True)
        raw=run(laser,'test',src,'--json',reject=True)
        assert json.loads(raw)['failed']>0,row
        rejected.append(row)
    evidence['rung2']=dict(vectors=len(rows),tests=res['passed'],arms=res['arms'],wasm=count,
        rejected=rejected,vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    evidence['rung3']='See ../evidence.json for the combined overlay'
    (group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
