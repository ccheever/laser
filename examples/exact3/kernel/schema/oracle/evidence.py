"""Do not publish successful evidence if any command or count fails."""
from pathlib import Path
import os, platform, json, subprocess, re, collections, csv
S=Path(os.environ['S'])
report=Path('evidence.json')
def compiler_pin():
    return os.environ.get('K_PIN') or os.environ['LASER_PIN']
result=dict(compiler=compiler_pin(),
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
    rustc=subprocess.check_output(['rustc','--version'],cwd=os.environ['R'],text=True).strip()
    assert rustc.split()[1]=='1.100.1',rustc
    result['rustc']=rustc
    h=hashlib.sha256()
    for path,*_ in list(csv.reader(Path('coverage.csv').read_text().splitlines()))[1:]:
        h.update((Path(os.environ['R'])/path).read_bytes())
    result['rust_sources_sha256']=h.hexdigest()
    assert h.hexdigest()=="6982cd66ac9c220b5c2a61b83a9f27e2b6d40d772697b0647f17ad1b7d672bf2"
    clean=dict(os.environ)
    for k in ('R','RUST_TREE','EXACT3_BASE','KPORT','LANE_ROOT','LANE'):
        clean.pop(k,None)
    with (S/'standalone.log').open('w') as log:
        subprocess.run(['bash','check.sh','k-only'],env=clean,check=True,stdout=log,stderr=subprocess.STDOUT)
    text=run(['bash','oracle/run.sh'],'checks.log')
    r1=result['rungs'][1]=dict(commands=['check.sh k-only (no Rust tree)','python3 build/generate.py','cmp rom.lsrk $S/rom.lsrk','python3 join.py --replay'])
    assert 'C11 header passed' in text and 'C11 header passed' in (S/'standalone.log').read_text()
    r1['commands'].append('clang -std=c11 -fsyntax-only including schema.h (standalone and replay)')
    assert 'schema validation passed' in text and 'typed schema reader matched' in text
    standalone=(S/'standalone.log').read_text()
    shared=re.search(r'/consumer\.lsrk: (\d+)/(\d+) passed',standalone)
    wasm=re.search(r'^wasm (\d+)$',standalone,re.M)
    assert shared and wasm and int(shared[1])==int(shared[2])==int(wasm[1])==9
    ok,total=map(int,re.search(r'built consumer .*LEAN (\d+)/(\d+)',standalone).groups())
    r1['shared']=dict(tests=int(shared[1]),wasm_run=int(wasm[1]),approved=ok,residual=total-ok)
    r1['commands']+=['python3 publish.py','bash oracle/shared.sh (K consumer on three arms and Wasm)','compare typed and generic K reader images']
    r1['digest']=re.search(r'digest (0x[0-9a-f]+)',text)[1]
    r1['indexed_bytes']=int(re.search(r'indexed bytes (\d+)',text)[1])
    for name in ['reader','audit','library']:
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
    assert r1['wasm_run']==tests['schema']-3, 'missing Wasm schema exports'
    cases=collections.Counter(x.split('\t')[0] for x in (S/'vectors.tsv').read_text().splitlines())
    mutations=run(['python3','oracle/mutate.py'],'refusals.log')
    refused=collections.Counter(re.findall(r'mutant \d+ (\w+) refused',mutations))
    assert refused==collections.Counter(x.split('\t')[0] for x in Path('oracle/mutations.tsv').read_text().splitlines())
    result['rungs'][2]=dict(commands=['bash oracle/record.sh','cmp oracle/vectors.tsv $S/vectors.tsv','laser test schema.lsrk --target=native64','oracle/main.rs via oracle/run.sh','python3 oracle/mutate.py'],tests=tests,vector_count=sum(cases.values()),vectors=cases,refused=refused,extra_native=[x for x in text.splitlines() if x.startswith(('alert ','controls ','detent ','vocabulary ','tables ','bars ','enums ','text '))])
    assert 'checked hash overflow observed in all three arms' in mutations
    result['rungs'][2]['checked_hash_overflow_arms']=3
    traps=dict(re.findall(r'guard trap (\w+) (\w+)',mutations))
    assert traps=={'axis_letter':'Overflow','child_lengths':'Bounds'}
    result['rungs'][2]['guard_traps']=traps
    integrated=run(['python3','oracle/adapter/run.py'],'integrated.log')
    counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',integrated)
    assert counts==[('12','0'),('37','1')]
    result['rungs'][3]=dict(commands=['python3 oracle/adapter/run.py'],counts={key:dict(passed=int(x),ignored=int(y)) for key,(x,y) in zip(['exact-schema','exact-scene-images'],counts)})
    assert result['compiler']==compiler_pin(), 'compiler pin changed during run'
    result['passed']=True
try:
    collect()
finally:
    report.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
