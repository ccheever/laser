"""Sample one deterministic independent kmutate fault per source, serially."""
import os, subprocess, sys, json
from pathlib import Path as P

out=P('oracle/mutations')
out.mkdir(exist_ok=True)
env=dict(os.environ,WEB_RESOURCES_ORIGIN=str(P.cwd()))
command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export TMPDIR="$CARGO_TARGET_DIR/resources_audit"; mkdir -p "$TMPDIR"; python3 -B oracle/check.py replay'
failures=[]
for path in sorted(map(P,sys.argv[1:]) if sys.argv[1:] else P('.').glob('*.lsrk')):
    print(path,flush=True)
    test=command
    if path.stem in ('closure','heading'):
        test=command.replace('resources_audit','resources_audit_'+path.stem).replace('check.py replay','focused.py '+path.stem)
    args=['kmutate',str(path),'--root','.','--max','1','--timeout','2400','--seed','1',
          '--out',str((out/(path.stem+'.tsv')).resolve()),'--run',test]
    task=subprocess.run(args,env=env)
    if task.returncode: failures.append(path.name)
    else:
        pins=out/'pins.json'
        data=json.loads(pins.read_text()) if pins.exists() else {}
        data[path.stem]=os.environ['K_PIN']
        pins.write_text(json.dumps(data,sort_keys=True,indent=2)+'\n')
if failures: raise SystemExit('inspect '+str(failures))
