"""Preserve upstream failures as failures, including the stock census."""
from pathlib import Path
import collections,hashlib,re,shlex,sys
sys.path.insert(0,str(Path(__file__).parent/'adapter'))
import overlay

def report(work,mode):
    text=(work/(mode+'.log')).read_text()
    row=dict(command=shlex.join(overlay.cmd),configuration=mode,
             exit=int((work/(mode+'.exit')).read_text()))
    outcomes=[]
    package=''
    for line in text.splitlines():
        if line.strip().startswith('Running '):
            package=re.search(r'exact-(core-plan|engine-origin)',line)[0]
            suite=line.split(' (')[0].strip()
        elif line.strip().startswith('Doc-tests '):
            package=line.split()[-1].replace('_','-')
            suite='doc'
        elif m:=re.match(r'^test (.+?) \.\.\. (ok|FAILED|ignored)\b',line):
            outcomes.append((package,suite,m[1],m[2]))
    for name in ('exact-core-plan','exact-engine-origin'):
        row[name]=dict(collections.Counter(status for p,_,_,status in outcomes if p==name))
    row['failures']=[case for *_,case,s in outcomes if s=='FAILED']
    table=work/(mode+'.tsv')
    if table.exists():row['census_sha256']=hashlib.sha256(table.read_bytes()).hexdigest()
    if row['exit']:
        row['error']=[line for line in text.splitlines() if 'census differs' in line or line.startswith('error:')][:6]
    print(row,flush=True)
    return row,sorted(outcomes)

def check(work,rust,entries):
    outcomes=[]
    for mode in ('stock','adapter'):
        overlay.execute(mode,rust,work)
        row,cases=report(work/'logs',mode)
        entries.append(row)
        outcomes.append(cases)
    same=outcomes[0]==outcomes[1] and bool(outcomes[0])
    work=work/'logs'
    tables=all((work/(m+'.tsv')).exists() for m in ['stock','adapter']) and (work/'stock.tsv').read_bytes()==(work/'adapter.tsv').read_bytes()
    entries.append(dict(command='compare every test outcome and census bytes',exit=int(not(same and tables)),same_tests=same,same_census=tables,tests=len(outcomes[0])))
    print(entries[-1],flush=True)
    if any(row['exit'] for row in entries):raise SystemExit(1)
