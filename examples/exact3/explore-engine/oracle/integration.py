"""Compare the complete unfiltered stock and adapter test logs."""
from pathlib import Path
import hashlib
import csv
import join
import json
import os
import re
import subprocess as sp
import sys

ARGS = ['cargo','test','--profile','host-dev','--locked','--offline','--no-fail-fast','-p',
        'exact-explore-engine','--','--test-threads=1']

def suite(path, log):
    with log.open('w') as f:
        result=sp.run(ARGS,cwd=path,stdout=f,stderr=sp.STDOUT)
    return result.returncode

def summary(path,log,status):
    text=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    totals=dict(zip(['passed','failed','ignored'],[sum(map(int,z)) for z in zip(*counts)]))
    failures=sorted(re.findall(r'^test (.*) \.\.\. FAILED$',text,re.M))
    tests=sorted(re.findall(r'^test (.*) \.\.\. (ok|FAILED|ignored)',text,re.M))
    errors=[s[:600].replace(str(path),'$RUST_TREE') for s in re.findall(r'panicked at ([^\n]+\n[^\n]+(?:\n  (?:left|right): [^\n]+)*)',text)]
    record=dict(command=' '.join(ARGS),exit=status,failures=failures,diagnostics=sorted(errors),
                suites=len(counts),tests_sha256=hashlib.sha256(json.dumps(tests).encode()).hexdigest(),**totals)
    if status and not failures:
        record['output']=text[-2500:].replace(str(path),'$RUST_TREE')
    return record

def record(work,rust,stock,adapter):
    report=json.loads((work/'differential.json').read_text())
    assert hashlib.sha256((work/'ee.lsrk').read_bytes()).hexdigest()==report['rung1']['source_sha256']
    assert (work/'ee.lsrk').read_text()==join.source()
    assert hashlib.sha256(join.cases().encode()).hexdigest()==report['oracle']['sha256']
    samples=[]
    for source in sorted(Path('.').glob('*.lsrk')):
        with (work/(source.stem+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==3 and all(r['result']=='refused' for r in rows),source
        for r in rows:
            samples.append({k:r[k] for k in ('file','line','was','became','result')})
    report['kmutate']=dict(command='python3 oracle/sample.py run',seed=1,per_file=3,
                           refused=len(samples),samples=samples)
    for src in Path('oracle/adapter').glob('*.rs'):
        assert src.read_bytes()==(work/'workspace/explore-engine/src'/src.name).read_bytes()
    for src in (rust/'explore-engine').rglob('*.rs'):
        rel=src.relative_to(rust)
        if 'tests' in rel.parts or src.name=='tests.rs':
            assert src.read_bytes()==(work/'workspace'/rel).read_bytes()
    same=stock['tests_sha256']==adapter['tests_sha256'] and stock['suites']==adapter['suites']==10
    dependent=[]
    metadata=json.loads(sp.check_output(['cargo','metadata','--offline','--locked','--no-deps','--format-version=1'],cwd=rust))
    for p in metadata['packages']:
        if any(d['name']=='exact-explore-engine' for d in p['dependencies']):
            dependent.append(p['name'])
    report['rung3']=dict(commands=['python3 oracle/adapter/install.py','cargo metadata --offline --locked --no-deps --format-version=1'],
                        reference=stock,adapter=adapter,same_named_outcomes=same,dependent_packages=dependent,
                        attained=False)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    for name,result in [('reference',stock),('adapter',adapter)]:
        print(name,result,flush=True)
    print('Matching named outcomes:',same,'Dependents:',dependent)
    return int(bool(stock['exit'] or adapter['exit'] or not same or not dependent))

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'ee_verified'
    rust=Path(os.environ['RUST_TREE']).resolve()
    os.environ.update(K_DIR=str(work),K_BINDINGS=str(work/'ee.rs'))
    sp.run([sys.executable,'oracle/adapter/install.py'],check=True)
    rows=[]
    for path,name in [(rust,'reference'),(work/'workspace','adapter')]:
        log=work/(name+'.log')
        status=suite(path,log)
        rows.append(summary(path,log,status))
    sys.exit(record(work,rust,*rows))
