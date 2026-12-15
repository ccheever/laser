"""Do not publish successful evidence if any command or count fails."""
from pathlib import Path
import os, platform, json, subprocess, re, collections, csv
S=Path(os.environ['S'])
report=Path('evidence.json')
result=dict(compiler=(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
            exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
            host=platform.platform(),passed=False,rungs={})
def run(args,log):
    with (S/log).open('w') as f:
        p=subprocess.run(args,stdout=f,stderr=subprocess.STDOUT)
    text=(S/log).read_text()
    print(text[-2500:],flush=True)
    p.check_returncode()
    return text
def collect():
    import hashlib
    h=hashlib.sha256()
    for path,*_ in list(csv.reader(Path('coverage.csv').read_text().splitlines()))[1:]:
        h.update((Path(os.environ['R'])/path).read_bytes())
    result['rust_sources_sha256']=h.hexdigest()
    assert h.hexdigest()=="6982cd66ac9c220b5c2a61b83a9f27e2b6d40d772697b0647f17ad1b7d672bf2"
    text=run(['bash','oracle/run.sh'],'checks.log')
    r1=result['rungs'][1]=dict(commands=['python3 build/generate.py','python3 join.py'])
    assert 'schema validation passed' in text
    r1['digest']=re.search(r'digest (0x[0-9a-f]+)',text)[1]
    r1['indexed_bytes']=int(re.search(r'indexed bytes (\d+)',text)[1])
    for name in ['reader','audit']:
        log=(S/(name+'.log')).read_text()
        ok,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',log).groups())
        r1[name]=dict(approved=ok,residual=total-ok)
    for target in ['native64','wasm32']:
        r1['commands']+=['laser verify schema.lsrk --target='+target+' --lean','laser build schema.lsrk --release --target='+target+' --lean']
        d=json.loads((S/(target+'.json')).read_text())
        assert d['ok'] and d['lean_certify_ok'] and d['verification_mode']=='lean4'
        ok=d['lean_approved_sites']
        r1[target]=dict(approved=ok,residual=d['lean_total_sites']-ok)
    r1['wasm_run']=int(re.search(r'wasm (\d+)',text)[1])
    tests={name:int(n) for name,n,total in re.findall(r'/(reader|audit|schema)\.lsrk: (\d+)/(\d+) passed',text) if n==total}
    assert len(tests)==3
    cases=collections.Counter(x.split('\t')[0] for x in (S/'vectors.tsv').read_text().splitlines())
    mutations=run(['python3','oracle/mutate.py'],'refusals.log')
    refused=collections.Counter(re.findall(r'mutant \d+ (\w+) refused',mutations))
    assert sum(refused.values())==len(Path('oracle/mutations.tsv').read_text().splitlines())
    result['rungs'][2]=dict(commands=['bash oracle/record.sh','cmp oracle/vectors.tsv $S/vectors.tsv','laser test schema.lsrk --target=native64','oracle/main.rs via oracle/run.sh','python3 oracle/mutate.py'],tests=tests,vector_count=sum(cases.values()),vectors=cases,refused=refused,extra_native=[x for x in text.splitlines() if x.startswith(('alert ','controls ','detent ','vocabulary ','tables ','bars ','enums ','text '))])
    integrated=run(['python3','oracle/adapter/run.py'],'integrated.log')
    counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',integrated)
    assert len(counts)==2 and counts[0][0]=='12' and int(counts[1][0])>0
    result['rungs'][3]=dict(commands=['python3 oracle/adapter/run.py'],counts={key:dict(passed=int(x),ignored=int(y)) for key,(x,y) in zip(['exact-schema','exact-scene-images'],counts)})
    assert result['compiler']==(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(), 'compiler pin changed during run'\n    result['passed']=True
try:
    collect()
finally:
    report.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
