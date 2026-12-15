import os,subprocess,sys
from pathlib import Path
work=Path(os.environ["CARGO_TARGET_DIR"])/"clipboard_faults"
work.mkdir(exist_ok=True)
env=dict(os.environ,TMPDIR=str(work))
command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . oracle/sdk.sh; python3 -B oracle/fault.py'
for path in sorted(Path('.').glob("*.lsrk")):
    if sys.argv[1:] and path.stem not in sys.argv[1:]: continue
    print('Testing',path,flush=True)
    tsv=work/(path.stem+'.tsv')
    tsv.unlink(missing_ok=True)
    r=subprocess.run(['kmutate',path.name,'--root','.', '--max','40','--jobs',os.environ.get('CLIP_JOBS','1'),'--seed','1','--run',command,'--out',tsv],env=env)
    assert r.returncode in (0,1) and tsv.exists(),path
rows=[]
for path in sorted(Path('.').glob("*.lsrk")):
    file=work/(path.stem+'.tsv')
    if not file.exists():continue
    lines=file.read_text().splitlines()
    rows.extend(lines if not rows else lines[1:])
Path('oracle/kmutate.tsv').write_text('\n'.join(rows)+'\n')
for row in rows[1:]:
    if 'SURVIVED' in row: print(row)
assert all(r.split("\t")[5]=="refused" for r in rows[1:]), "Inspect surviving or timed-out mutations"
