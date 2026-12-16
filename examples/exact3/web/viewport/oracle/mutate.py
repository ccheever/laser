"""Use the portable artifact for a bounded fault sample per production module."""
import os,sys,subprocess,shlex,csv,json,shutil
from pathlib import Path
from collections import Counter

def trial():
    root=Path(os.environ['VP_ROOT'])
    work=Path(os.environ['VP_MUT'])
    src=work/'changed.lsrk'
    src.write_text('\n'.join(Path(p).read_text() for p in (root/'order').read_text().splitlines()))
    private='\n'.join((root/'oracle'/name).read_text() for name in ['private.lsrk','limits.lsrk','audit_limits.lsrk','seam_tests.lsrk','parts_tests.lsrk','round2_regressions.lsrk']).replace('pub fn test_', '@export_abi\npub fn test_')
    src.write_text(src.read_text()+'\n'+private)
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',work/'changed.wasm'],check=True)
    subprocess.run(['node','oracle/wasm.mjs',work/'changed.wasm',str(private.count('@export_abi'))],check=True,cwd=root)

def sweep(work):
    here=work/'mut'
    here.mkdir(exist_ok=True)
    seed=here/'src'
    seed.mkdir(exist_ok=True)
    for p in Path('order').read_text().splitlines(): shutil.copy(p,seed)
    for p in [*Path('vendor/base').glob('*.lsrk'),*Path('vendor/contract').glob('*.lsrk'),Path('../types.lsrk'),Path('oracle/vendor/web/sanitize/sanitize.lsrk')]:
        shutil.copy(p,here)
    from stage import stage
    stage(here)
    env=dict(os.environ,VP_ROOT=str(Path.cwd()),VP_MUT=str(here),TMPDIR=str(here))
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$VP_ROOT/oracle/mutate.py" trial'
    results=[]
    for name in Path('round2.order').read_text().splitlines():
        p=seed/name
        out=here/(p.name+'.tsv')
        args=['kmutate',p,'--root',seed,'--max','3','--timeout','180','--seed','1879','--out',out,'--run',cmd]
        proc=subprocess.run(args,env=env,text=True,capture_output=True)
        log=proc.stdout+proc.stderr
        print(log[-900:],flush=True)
        (here/(p.name+'.log')).write_text(log)
        if proc.returncode not in (0,1) or 'unchanged copy passed' not in log: raise RuntimeError(log[-1500:])
        with out.open() as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert rows
        results.extend(rows)
    (work/'faults.json').write_text(json.dumps(results,indent=2)+'\n')
    return Counter(r['result'] for r in results)

if __name__=='__main__':
    if sys.argv[1:] == ['trial']: trial()
    else: print(sweep(Path(os.environ['CARGO_TARGET_DIR'])/'viewport'))
