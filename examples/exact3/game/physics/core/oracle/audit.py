"""Rebuild K in each kmutate copy. Verify every surviving edit by identity."""
import csv,json,os,re,subprocess,sys
from pathlib import Path
from audit_inputs import inputs,digest
pin=os.getenv('K_PIN') or os.environ['LASER_PIN']
receipt=Path('oracle/audit.json')
prior=json.loads(receipt.read_text()) if receipt.exists() else {}
s=Path(os.environ['S'])/'mutation-audit'
s.mkdir(exist_ok=True)
files=Path('modules').read_text().split()
def identity(r):
    return tuple(r[k] for k in ['file','line','was','became'])
equivalent={identity(r):r['reason'] for r in csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t')}
report={}
status=0
for file in files:
    if file.startswith('vendor/'):continue
    out=s/(Path(file).stem+'.tsv')
    command='if [ -n "${PC_ENV:-}" ]; then . "$PC_ENV"; fi; python3 oracle/mutant.py '+file
    cmd=['kmutate',file,'--root','.','--fast',command,'--run',command+' --native','--seed','1','--max','40','--jobs','2','--timeout','60','--out',str(out)]
    parts=inputs(file)
    key=digest(parts)
    previous=prior.get(file,{})
    # Output paths vary across isolated runs and are redacted in receipts.
    signature=cmd[:-1]+['$S/mutation-audit/'+out.name]
    if previous.get('inputs_sha256')==key and previous.get('inputs')==parts and previous.get('laser')==pin and previous.get('command')==signature:
        rows=previous['rows']
        counts=re.search(r'(\d+) possible faults, trying (\d+)',previous['output'])
        assert counts and min(40,int(counts[1]))==int(counts[2])==len(rows),file
        assert file=='types.lsrk' or rows,file
        for row in rows:
            assert row['file']==file
            if row['result']=='refused':continue
            assert row['result']=='SURVIVED' and equivalent.get(identity(row))==row['equivalence'],row
        assert previous['exit']==int(any(row['result']=='SURVIVED' for row in rows))
        print('retained',file,previous['laser'],flush=True)
        report[file]=previous
        continue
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
    report[file]=dict(laser=pin,inputs=parts,inputs_sha256=key,command=signature,exit=result.returncode,output=result.stdout,rows=rows)
    # Preserve completed trials even when a later job is interrupted.
    receipt.write_text(json.dumps({**prior,**report},indent=2)+'\n')
sys.exit(status)
