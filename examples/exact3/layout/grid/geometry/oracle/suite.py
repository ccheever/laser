"""Exercise private Rust grid routines without rewriting their implementations."""
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path('oracle').resolve()))
import check
import groups
from check import evidence, laser, root, run, rust, work
from replay import literal

group = Path('geometry')
oracle = group/'oracle'
vectors = oracle/'vectors.tsv'

def build():
    if shutil.which("llvm-ar"):
        (work/'ar').symlink_to(shutil.which('llvm-ar'))
        os.environ['PATH']=str(work)+os.pathsep+os.environ['PATH']
    prod=groups.production([group],Path('shared.lsrk').read_text(),distribution=False)
    prod+='\n'+(oracle/'boundary.lsrk').read_text()
    for file in ('codec.lsrk','entry.lsrk'):
        prod+='\n'+(oracle/'full'/file).read_text()
    src=work/'geo.lsrk'
    src.write_text(prod)
    abi=work/'abi'
    abi.mkdir()
    proof=json.loads(run(laser,'build',src,'--lean','--release','--static-lib',abi/'libgeo.a',
                         '--emit-abi',abi,'--json'))
    assert proof['ok'] and proof['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=proof['lean_approved'],residual=proof['lean_total']-proof['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for name in ('geo.rs','libgeo.a'):
            shutil.copyfile(abi/name,Path(os.environ['GRID_STAGE'])/name)
    return prod,src

def harvest():
    os.environ['GRID_CAPTURE']=str(oracle.resolve())
    # The parent enables ThinLTO. Our portable Cargo profile emits native objects.
    flags=[flag for flag in check.harness() if not flag.startswith('-Clto=')]
    tree=work/'src'
    shutil.copytree(rust/'layout/grid/src',tree)
    with (tree/'lib.rs').open('a') as out:
        out.write('\n'+(oracle/'harvest.rs').read_text())
    with (tree/'lib.rs').open('a') as out:
        out.write('\n'+(oracle/'natural.rs').read_text())
    with (tree/'geometry.rs').open('a') as out:
        out.write("""
pub(crate) fn probe_box(tree:&dyn LayoutTree,node:NodeKey,depth:u8,left:&mut u16)->bool {
    natural_box(tree,node,tree.style(node),depth,left)
}
""")
    exe=work/'harvest'
    run('rustc',tree/'lib.rs',*flags,'-o',exe,cwd=rust)
    rows=run(exe)
    # Repeat the harvest through the real adapter, including the projection
    # from Rust enum values and the unpacking of signed answers and errors.
    from install import install
    from measure import native_flags
    install(work)
    shutil.copyfile(oracle/'adapter/style.rs',tree/'style.rs')
    probe=work/'forwarded'
    run('rustc',tree/'lib.rs',*flags,*native_flags(),'-o',probe,cwd=rust)
    forwarded=run(probe)
    if forwarded!=rows:
        from itertools import zip_longest
        for index,(a,b) in enumerate(zip_longest(rows.splitlines(),forwarded.splitlines())):
            assert a==b,(index,a,b)
        raise AssertionError('geometry adapter changed vector formatting')
    evidence['adapter_rows']=len(rows.splitlines())
    if vectors.read_bytes()!=rows.encode():
        raise AssertionError('helper capture differs from committed vectors.tsv')
    return rows.splitlines()

def replay(rows):
    cases={}
    count=0
    for row in rows:
        op,*args=row.split('\t')
        expected=args.pop()
        if op=='alignment':
            assert len(expected)==200
            labels=('tag','own','safe','fallback','axis')
            params=', '.join(f'{k}: {v}' for k,v in zip(labels,args))
            call=f'gd_replay_alignment({params}, expected: {literal(expected)})'
            count+=100
        elif op=='captured':
            labels='tag align_self safe fallback axis pm pd cm cd'.split()
            assert len(labels)==len(args)
            call='gd_alignment_bits('+', '.join(f'{k}: {v}' for k,v in zip(labels,args))+f')=={expected}'
            count+=1
        elif op=='natural':
            depth,budget,words,data=args
            call=f'gd_natural_bytes(depth: {depth}, budget: {budget}, words: {words}, data: {literal(data)})=={expected}'
            count+=1
        elif op.endswith('_bits'):
            import re
            params=re.search(r'fn gd_'+op+r'\(([^)]+)\)',(oracle/'boundary.lsrk').read_text())[1]
            labels=[x.strip().split(':')[0] for x in params.split(',')]
            assert len(labels)==len(args)
            call=f'gd_{op}('+', '.join(f'{k}: {v}' for k,v in zip(labels,args))+f')=={expected}'
            count+=1
        else:
            call=f'gd_{op}({args[0]})=={expected}'
            count+=1
        cases.setdefault(op,[]).append(f'\tif not ({call}): return false')
    tests={k:f'pub fn test_gd_{k}() -> bool:\n\tfacets fuel\n'+'\n'.join(v)+'\n\treturn true\n' for k,v in cases.items()}
    return count,tests

def main():
    prod,src=build()
    if sys.argv[1:]==['build']:
        return
    if sys.argv[1:] in (['bench'], ['walk-bench']):
        from measure import benchmark
        return benchmark(walk=sys.argv[1]=='walk-bench')
    mutations=(oracle/'mutations.tsv').read_text().splitlines()
    for row in mutations:
        _,old,new=row.split('\t')
        assert prod.count(old)==1 and old!=new,row
    count,tests=replay(harvest())
    tests['missing_root']=(oracle/'missing_root.lsrk').read_text()
    helper=(oracle/'replay.lsrk').read_text()
    test=work/'cases.lsrk'
    test.write_text(prod+'\n'+helper+'\n'.join(tests.values()))
    result=json.loads(run(laser,'test',test,'--json'))
    assert result['ok'] and result['passed']==len(tests)
    print('Geometry vectors',count,result,flush=True)
    wasm=work/'geo.wasm'
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',wasm)
    wasm_cases=int(run('node',oracle/'wasm.js',wasm))
    assert wasm_cases==count
    rejected=[]
    mutant=work/'mutant.lsrk'
    for row in mutations:
        name,old,new=row.split('\t')
        assert prod.count(old)==1,old
        mutant.write_text(prod.replace(old,new)+'\n'+helper+tests[name])
        raw=run(laser,'test',mutant,'--json',reject=True)
        assert json.loads(raw)['failed']==1,raw
        rejected.append(row)
    evidence['rung2']=dict(vectors=count,arms=result['arms'],tests=result['passed'],
                           wasm=wasm_cases,rejected=rejected,
                           vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    evidence['rung3']='See ../evidence.json for integrated bypasses'
    # Cargo can report the logical target path even when TMPDIR resolves
    # a symlink. Keep both forms out of the replayable command list.
    evidence['commands']=[cmd.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
                          for cmd in evidence['commands']]
    assert evidence['compiler']==os.environ['K_PIN']
    assert evidence['rustc'].startswith('rustc 1.100.1 ')
    (Path(os.environ['GD_RESULTS'])/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('Geometry mutations rejected',len(rejected),flush=True)

if __name__=='__main__':
    main()
