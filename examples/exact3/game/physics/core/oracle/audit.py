"""Rebuild K in each kmutate copy. Verify every surviving edit by identity."""
import csv,json,os,subprocess,sys
from pathlib import Path
s=Path(os.environ['S'])/'mutation-audit'
s.mkdir(exist_ok=True)
files=Path('modules').read_text().split()
complete={f for r in csv.DictReader(open('coverage.csv')) if r['status']=='complete' for f in r['k_paths'].split()}
def identity(r):
    return tuple(r[k] for k in ['file','line','was','became'])
equivalent={identity(r):r['reason'] for r in csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t')}
report={}
status=0
for file in files:
    if file.startswith('vendor/'):continue
    out=s/(Path(file).stem+'.tsv')
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutant.py '+file
    cmd=['kmutate',file,'--root','.','--run',command,'--seed','1','--max','40' if file in complete else '4','--jobs','2','--timeout','60','--out',str(out)]
    if out.exists():out.unlink()
    result=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:1300],flush=True)
    rows=list(csv.DictReader(out.open(),delimiter='\t')) if out.exists() else []
    for row in rows:
        if row['result']=='SURVIVED' and equivalent.get(identity(row)):
            row['equivalence']=equivalent[identity(row)]
        elif row['result']!='refused':
            print('unexplained',row,flush=True)
            status=1
    # kmutate returns 1 on survivors, even when accounted for above.
    if result.returncode and not (result.returncode==1 and any('equivalence' in r for r in rows)):status=1
    if file!='types.lsrk' and not rows:status=1
    report[file]=dict(command=cmd,exit=result.returncode,output=result.stdout,rows=rows)
    Path("oracle/audit.json").write_text(json.dumps(report,indent=2)+'\n')
sys.exit(status)
