"""Keep both Cargo results and gate on differential parity."""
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
    result=compare(work/'logs',outcomes,entries)
    entries.append(result)
    print(result,flush=True)
    if result['exit']:raise SystemExit(1)

def compare(logs,outcomes,entries):
    stock,adapted=outcomes
    packages={p for p,_,_,status in stock if status=='ok'}
    same=(stock==adapted and packages=={'exact-core-plan','exact-engine-origin'})
    # A missing executable or build failure must not look like parity.
    complete=all(row['exit']==(101 if row['failures'] else 0) for row in entries)
    a,b=(logs/(m+'.tsv') for m in ['stock','adapter'])
    tables=(a.is_file() and b.is_file() and a.stat().st_size>0 and a.read_bytes()==b.read_bytes())
    return dict(command='compare every test outcome and census bytes',
                exit=int(not(same and tables and complete)),same_tests=same,same_census=tables,
                cargo_completed=complete,tests=len(stock))
