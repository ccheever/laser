"""Replay the committed vectors in the directory supplied by kmutate."""
from pathlib import Path
import os, re, subprocess, sys, tempfile
from embed import embed
from vectors import header_tests, diagnostic_tests

def source():
    code='\n'.join(Path(name+'.lsrk').read_text() for name in Path('order').read_text().split())
    replay,_,_=embed(Path('oracle/vectors.txt').read_text())
    tests='\n'.join([Path('session.lsrk').read_text(),
        header_tests(Path('oracle/simple.txt').read_text().splitlines()),diagnostic_tests(),replay,Path('oracle/edges.lsrk').read_text()])
    driver=['pub fn labi_trial() -> u32:', '\tfacets no_gc, fuel']
    cases=re.findall(r'^pub fn (test_labi_\w+)\(\) -> (bool|u32):',tests,re.M)
    assert cases and len(cases)==len(re.findall(r'^pub fn test_',tests,re.M))
    for i,(name,kind) in enumerate(cases,1):
        clause=f'not {name}()' if kind=='bool' else f'{name}()!=0'
        driver.append(f'\tif {clause}: return {i}')
    return '\n'.join([code,tests,*driver,'\treturn 0',''])

def run(*args, **kwargs):
    return subprocess.check_output(args,cwd=work,text=True,**kwargs).strip()

if __name__=='__main__':
    laser=os.environ['LASER']
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        work=Path(tmp).resolve()
        (work/'test.lsrk').write_text(source())
        result=run(laser,'run','test.lsrk','--entry','labi_trial')
        if result!='0':
            sys.exit('vector group failed: '+result[:240])
        if 'header' in sys.argv or 'encode' in sys.argv:
            logic='\n'.join(Path(x+'.lsrk').read_text() for x in Path('order').read_text().split())
            (work/'logic.lsrk').write_text(logic)
            run(laser,'build','logic.lsrk','--lean','--release','--emit-abi','bindings','--static-lib','liblogic.a')
            run('rustc','--edition=2021',str(Path('oracle/boundary.rs').resolve()),'-L','.', '-l','static=logic','-o','bounds',
                env=dict(os.environ,LABI_HEADER=str(work/'bindings/logic.rs')))
            run(work/'bounds')
        if 'owner' in sys.argv:
            state='\n'.join(Path(x+'.lsrk').read_text() for x in ['types','session','owner'])
            (work/'state.lsrk').write_text(state)
            run(laser,'build','state.lsrk','--owner','LabiRecorders','--lean','--release','--emit-abi','owner','--static-lib','libstate.a')
            run('rustc','--edition=2021',str(Path('oracle/owner.rs').resolve()),'-L','.', '-l','static=state','-o','probe',
                env=dict(os.environ,LABI_OWNER=str(work/'owner/state.rs'),LABI_SIMPLE=str(Path('oracle/simple.txt').resolve())))
            run(work/'probe')
