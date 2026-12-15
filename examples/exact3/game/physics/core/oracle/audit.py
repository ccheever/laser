"""Four deterministic additional kmutate faults per module, including shared types."""
import csv,json,os,shutil,subprocess,sys
from pathlib import Path
s=Path(os.environ['S'])/'mutation-audit'
s.mkdir(exist_ok=True)
root=s/'case'
files=Path('modules').read_text().split()
for f in ['modules',*files,*('oracle/'+p for p in ['shapes.lsrk','replay.lsrk','vectors.txt','mutant.py','join.py'])]:
    (root/f).parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(f,root/f)
if Path('oracle/boundaries.lsrk').exists():shutil.copyfile('oracle/boundaries.lsrk',root/'oracle/boundaries.lsrk')
report={}
status=0
for file in files:
    if file.startswith('vendor/'):continue
    out=s/(Path(file).stem+'.tsv')
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutant.py '+file
    cmd=['kmutate',file,'--root','.','--run',command,'--seed','1','--max','4','--jobs','1','--timeout','60','--out',str(out)]
    if out.exists():out.unlink()
    result=subprocess.run(cmd,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:800],flush=True)
    rows=list(csv.DictReader(out.open(),delimiter='\t')) if out.exists() else []
    report[file]=dict(command=cmd,exit=result.returncode,output=result.stdout,rows=rows)
    status|=result.returncode or int(any(r['result']!='refused' for r in rows))
    Path("oracle/audit.json").write_text(json.dumps(report,indent=2)+'\n')
sys.exit(status)
