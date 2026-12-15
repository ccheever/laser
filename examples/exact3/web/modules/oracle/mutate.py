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
            deep=source.name in ('message.lsrk','common.lsrk')
            count='40' if deep else sys.argv[1] if len(sys.argv)>1 else '1'
            print(source.name,count,flush=True)
            target=P(os.environ['TMPDIR'])/(source.stem+'.tsv')
            target.unlink(missing_ok=True)
            status=subprocess.run(['kmutate',source.name,'--root','.', '--run',command,'--jobs','1','--seed','1241',
                            '--max',count,
                            '--out',P(os.environ['TMPDIR'])/(source.stem+'.tsv')]).returncode
            if not target.exists(): raise RuntimeError(f'{source} did not produce a mutation report')
            import csv
            def key(row): return tuple(row[k] for k in ('file','line','was','became'))
            with P('mutation-survivors.tsv').open() as f:
                same={key(row) for row in csv.DictReader(f,delimiter='\t') if row['reason'].strip()}
            with target.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
            assert len(rows)==int(count),source
            bad=[r for r in rows if r['result']!='refused']
            failed |= any(r['result']!='SURVIVED' or key(r) not in same for r in bad) or (not bad and status!=0)
        sys.exit(int(failed))
