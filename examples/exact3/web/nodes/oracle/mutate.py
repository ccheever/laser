"""Use the committed cases in an isolated copy per mutation."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

if __name__=='__main__':
    root=Path.cwd()
    work=Path(os.environ['TMPDIR'])/'mutations'
    if len(sys.argv)==1:
        work.mkdir(exist_ok=True)
        env=dict(os.environ,WEB_NODES_ORIGIN=str(root),TMPDIR=str(work))
        args=['--root','.', '--max',os.environ.get('WEB_NODES_MUTATIONS','1'),
              '--jobs','1','--timeout','3600',
              '--run','if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py replay']
        # Freeze a source tree for the duration of this pass.
        copy=work/'frozen'
        shutil.copytree(root,copy,dirs_exist_ok=True)
        failed=[]
        paths=sorted(root.glob('*.lsrk'))
        subset=os.getenv('WEB_NODES_CHANGED','').split()
        if subset:
            assert set(subset) <= {p.name for p in paths}
            paths=[p for p in paths if p.name in subset]
        for path in paths:
            report=work/(path.stem+'.tsv')
            cmd=['kmutate',path.name,*args,'--out',str(report)]
            print(' '.join(cmd),flush=True)
            rc=subprocess.call(cmd,cwd=copy,env=env)
            if rc or (report.exists() and 'SURVIVED' in report.read_text()): failed.append(path.name)
        print('Review',failed)
        sys.exit(bool(failed))
    else:
        from audit import audit
        import tempfile
        origin=Path(os.environ['WEB_NODES_ORIGIN'])
        with tempfile.TemporaryDirectory(dir=work.parent) as tmp:
            dest=Path(tmp)
            for name in ['types.lsrk','shared/plan_view.lsrk','sanitize/sanitize.lsrk']:
                shutil.copy(origin.parent/name,dest)
            for path in Path('vendor/base').rglob('*.lsrk'):
                shutil.copy(path,dest)
            for path in Path('vendor/contract').glob('*.lsrk'): shutil.copy(path,dest)
            from stage import stage_images, sources
            stage_images(origin.parent,dest)
            text=sources()
            refused=audit(text,(work.parent/'cases.txt').read_text(),dest)
            if refused: sys.exit(refused)
