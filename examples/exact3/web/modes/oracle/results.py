"""Summarize outer Cargo targets and compare publication trees."""
from collections import Counter
from pathlib import Path
import os, re, csv, json

work=Path(os.environ['TMPDIR'])
packages=['exact-web-routes-check','exact-static-web']
def published(label):
    base=work/label
    return {p.relative_to(base).as_posix():p.read_bytes() for p in base.rglob('*')
            if p.is_file() and p!=base/'trace'}

def compare(a,b):
    x,y=published(a),published(b)
    changed=sorted(k for k in x.keys()|y.keys() if x.get(k)!=y.get(k))
    def stable(data):
        return re.sub(rb'"file":"\.tmp\w{6}/',b'"file":"TEMP/',data)
    other=[k for k in changed if not (k.endswith('/provenance.json') and k in x and k in y and stable(x[k])==stable(y[k]))]
    def statuses(label):
        return dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',(work/(label+'.log')).read_text(),re.M))
    s,t=statuses(a),statuses(b)
    return dict(stock=len(x),linked=len(y),different=changed,after_temp_normalization=other,
                different_cases=sorted(k for k in s.keys()|t.keys() if s.get(k)!=t.get(k)))

def failures(log,label):
    root=Path('oracle/failures')
    root.mkdir(exist_ok=True)
    log=log.replace(str(work),'$TMPDIR').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
    log=re.sub(r'\x1b\[[;0-9]*m','',log)
    # Keep libtest diagnostics including assertion values and target summaries.
    blocks=[]
    for section in re.split(r'(?m)(?=^ +(?:Running .*\.rs \(|Doc-tests ))',log):
        if 'test result: FAILED' in section or 'error: test failed' in section:
            blocks.append(section.splitlines()[0]+'\n'+section[section.find('failures:'):] if 'failures:' in section else section)
    out=root/(label+'.txt')
    if blocks:
        out.write_text('\n'.join(l.rstrip() for l in '\n'.join(blocks).splitlines()).strip()+'\n')
    elif out.exists(): out.unlink()

def counts(label):
    data=(work/(label+'.log')).read_text()
    found=Counter()
    for part in re.split(r'(?m)^ +(?:Running .*\.rs \(|Doc-tests )',data)[1:]:
        rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',part,re.M)
        if not rows:
            found['incomplete']+=1
            continue
        found['targets']+=1
        found.update(dict(zip(['passed','failed','ignored'],map(int,rows[-1]))))
    assert found['targets'],label
    failures(data,label)
    return dict(found)

def integration():
    reports={label:counts(label) for label in ['capture','census','linked','linked-census',*packages]}
    return dict(suites=reports,pins=compare('capture','linked'),census=compare('census','linked-census'),
        commands=['cargo test --offline --locked --no-fail-fast -p exact-static-web '+args for args in
                  ['--test mode_pins -- --include-ignored --test-threads=1','--lib mode_census_tests -- --nocapture',
                   '--lib observe::probes -- --nocapture']]+['cargo test --offline --locked --no-fail-fast -p '+p for p in packages],
        failures='oracle/failures/')

def audit():
    totals=Counter()
    remaining=[]
    for path in sorted(Path('.').glob('*.lsrk')):
        file=Path('oracle/kmutate')/(path.stem+'.tsv')
        if not file.exists():
            assert path.name=='scripts.lsrk'
            continue
        for row in csv.DictReader(file.open(),delimiter='\t'):
            totals[row['result']]+=1
            if row['result']=='SURVIVED':
                remaining.append(tuple(row[k] for k in ('file','line','class','was','became')))
    reasons=[tuple(row[:5]) for row in list(csv.reader(open('mutation-survivors.tsv'),delimiter='\t'))[1:]]
    assert sorted(reasons)==sorted(remaining),(reasons,remaining)
    assert set(totals) <= {'refused','SURVIVED'}
    return dict(command='python3 -B oracle/audit.py',seed=1212,limit_per_file=40,
                files=len(list(Path('.').glob('*.lsrk'))), seeded=sum(totals.values()), results=dict(totals))

if __name__=='__main__': print(json.dumps(integration(),indent=2))
