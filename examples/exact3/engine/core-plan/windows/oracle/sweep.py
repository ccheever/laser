from pathlib import Path
import os,sys,csv,subprocess as sp
os.environ['CP_WINDOWS_ROOT']=str(Path.cwd())
dest=Path(os.environ['CARGO_TARGET_DIR'])/'cp_windows/sweep'
dest.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(dest)
names=sys.argv[1:] or [Path(p).stem for p in Path('join.txt').read_text().splitlines()]
for name in names:
    path=dest/(name+'.tsv')
    path.unlink(missing_ok=True)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py '+name
    result=sp.run(['kmutate',name+'.lsrk','--max',str(12 if name=='generations' else 6),'--root','.','--out',path,'--run',cmd])
    assert result.returncode in (0,1) and path.exists(),name
    (Path('oracle')/(name+'.tsv')).write_bytes(path.read_bytes())
