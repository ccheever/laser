from collections import Counter
import hashlib,os,re,subprocess
from overlay import cmd,execute

def stock(rust,work):
    (work/'stock.tsv').unlink(missing_ok=True)
    (work/'stock.exit').unlink(missing_ok=True)
    env=dict(os.environ,EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work/'stock.tsv'))
    with (work/'stock.log').open('w') as stream:
        r=subprocess.run(cmd,cwd=rust,env=env,stdout=stream,stderr=subprocess.STDOUT)
    (work/'stock.exit').write_text(str(r.returncode))

def summary(work,mode):
    text=(work/(mode+'.log')).read_text()
    exit_code=int((work/(mode+'.exit')).read_text())
    rows=Counter()
    counts={}
    failures=[]
    for line in text.splitlines():
        if line.strip().startswith(('Running ','Doc-tests ')):
            package='cost' if re.search('core[-_]cost',line) else 'plan'
        if m:=re.match(r'^test (.*?) \.\.\. (ok|FAILED|ignored)',line):
            rows[package,m[1],m[2]]+=1
        if m:=re.match(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',line):
            counts.setdefault(package,Counter()).update(dict(zip(('passed','failed','ignored'),map(int,m.groups()))))
        if line.startswith(('error','census differs','    `-p')) or 'panicked at' in line or line.endswith(' ... FAILED'):
            failures.append(re.sub(r' \(\d+\) panicked',' panicked',line.replace(str(work),'$BUILD')))
    ledger=work/(mode+'.tsv')
    result=dict(mode=mode,command=' '.join(cmd),exit=exit_code,packages=counts,failures=failures)
    if ledger.exists():
        result.update(census_sha256=hashlib.sha256(ledger.read_bytes()).hexdigest(),first_line=ledger.read_text().splitlines()[0])
    return rows,result

def collect(work,evidence):
    passed=True
    for mode in ['stock','probe','adapter']:
        rows,result=summary(work,mode)
        if mode=='stock':
            original=rows
            digest=result.get('census_sha256')
        else:
            extra=Counter({('plan','lists::probe::boundaries::list_boundaries','ok'):1}) if mode=='probe' else Counter()
            result.update(original_outcomes=rows==original+extra,same_census=bool(digest and result.get('census_sha256')==digest))
            if not result['original_outcomes']:
                print('Differences',list((rows-original-extra).items())[:12],list((original+extra-rows).items())[:12])
            passed &= result['original_outcomes'] and result['same_census']
        print(result,flush=True)
        evidence['rungs']['2' if mode=='probe' else '3'].append(result)
        passed &= result['exit']==0 and len(result['packages'])==2
    return passed
