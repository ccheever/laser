from pathlib import Path
import os,sys,subprocess,shutil,csv,json

work=Path(os.environ['TMPDIR'])
src=work/'audit'
src.mkdir(exist_ok=True)
for p in Path('.').glob('*.lsrk'):shutil.copy(p,src)
out=Path('oracle/kmutate')
out.mkdir(exist_ok=True)
args=sys.argv[1:] or [p.name for p in sorted(Path('.').glob('*.lsrk'))]
for name in args:
    path=out/(Path(name).stem+'.tsv')
    cmd=['kmutate',str(src/name),'--root',str(src),'--max','40','--jobs','2','--seed','1212','--timeout','45','--out',str(path),
         '--run','if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$WEB_MUTATE"']
    print('audit',name,flush=True)
    p=subprocess.run(cmd,text=True,capture_output=True,env=dict(os.environ,WEB_MUTATE=str(Path('oracle/mutate.py').resolve())))
    log=p.stdout+p.stderr
    (work/(name+'.log')).write_text(log)
    print(log[-600:],flush=True)
    if p.returncode not in (0,1) or ('unchanged copy passed' not in log and '0 possible' not in log):raise RuntimeError(log[:500])
