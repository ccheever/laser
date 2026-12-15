"""Build and run the unchanged replay suite in each kmutate working copy."""
import os
from pathlib import Path as P
import shutil, subprocess, sys, tempfile

def trial():
    from stage import stage
    from check import replay
    from vectors import replay as cases
    group=P(os.environ["MODULES_ROOT"])
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temp:
        d=P(temp)
        for p in P('vendor/base').glob('*/*.lsrk'): shutil.copy(p,d)
        shutil.copy(group.parent/'types.lsrk',d)
        tests='\n'.join([*replay(),*cases(),P('oracle/private.lsrk').read_text()])
        code=stage(d,group)+'\n'+tests
        src=d/'replay.lsrk'
        src.write_text(code)
        wasm=d/'replay.wasm'
        subprocess.run([os.environ['LASER'],'build',src,'--lean','--release','--target=wasm32','-o',wasm],check=True)
        subprocess.run(['node','oracle/wasm.mjs',wasm,str(tests.count('pub fn test_'))],check=True,timeout=15)

if __name__=='__main__':
    if '--trial' in sys.argv: trial()
    else:
        os.environ['MODULES_ROOT']=str(P.cwd())
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py --trial'
        failed=False
        for source in sorted(P.cwd().glob('*.lsrk')):
            print(source.name,flush=True)
            status=subprocess.run(['kmutate',source.name,'--root','.', '--run',command,'--jobs','1','--seed','1241',
                            '--max',sys.argv[1] if len(sys.argv)>1 else '40',
                            '--out',P(os.environ['TMPDIR'])/(source.stem+'.tsv')]).returncode
            failed |= status!=0
        sys.exit(int(failed))
