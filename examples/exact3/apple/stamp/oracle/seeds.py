"""Single-fault replays, each in its own K compilation unit."""
from pathlib import Path
import os,sys,subprocess

seeds={
    'manifest_impact':('return as_u32(table[tag])','return 0'),
    'classify':('return dev and reasons==0','return dev or reasons==0'),
    'gesture':('if nodes[i]!=0: return true','if nodes[i]!=0: return false'),
    'lib':('if done: return 7','if done: return 6'),
    'host_manifest':('if schema!=1: return 1','if schema!=2: return 1'),
    'fs_confined':('if executable: return 493','if executable: return 420'),
    'publication':('if empty: return 2','if empty: return 3'),
    'stamp':('if state==4 and not signer: return 6','if state==4 and signer: return 6'),
    'vectors':('if templates[i]!=0: return true','if templates[i]!=0: return false'),
    'build':('if actual==0 or wanted[depth]!=actual: return 5','if actual==0 or wanted[depth]==actual: return 5'),
    'plist':('return dot and not empty','return dot or not empty'),
    'info':('if (flags&4)!=0:', 'if (flags&4)==0:'),
    'privacy':('if slots[i]!=0:', 'if slots[i]==0:'),
}
def seeded(root,work,laser):
    checks=[]
    # M9 from the independent audit. Mutate the implementation only.
    browser='if ast_eq(a: key,b: b"webBrowser") and ast_eq(a: value,b: b"false"): return 0'
    extra=('classify',(browser,browser.replace('b"false"','b"true"')))
    first='let n=bindings.len/3\n  for i in 0..<n:'
    skip=('gesture',(first,first.replace('0..<n','1..<n')))
    overflow=('fs_confined',('total=total+%sizes[i]','total=total+sizes[i]'))
    for name,(before,after) in [*seeds.items(),extra,skip,overflow]:
        path=work/f'mutant_{name}.lsrk'
        subprocess.run([sys.executable,'oracle/replay.py',path,root/'oracle/vectors.tsv'],env=dict(os.environ,AST_ONLY=name),check=True)
        src=path.read_text()
        assert src.count(before)==1,(name,before)
        path.write_text(src.replace(before,after))
        wasm=path.with_suffix('.wasm')
        with path.with_suffix('.log').open('w') as log:
            subprocess.run([laser,'build',path,'--lean','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',wasm],stdout=log,stderr=log,check=True)
        p=subprocess.run(['node','oracle/run.js',wasm,str(src.count('pub fn test_ast_'))],text=True,capture_output=True,timeout=20)
        assert p.returncode and 'Error: laser_test_ast_'+name in p.stderr,(name,p.stdout,p.stderr[:300])
        checks.append(dict(file=name+'.lsrk',fault=[before,after],refused_by=next(line for line in p.stderr.splitlines() if line.startswith('Error: laser_test_ast_')).split()[-1]))
        print(checks[-1],flush=True)
    return checks
if __name__=='__main__':
    seeded(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'ast_work',os.environ['LASER'])
