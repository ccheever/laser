"""Compare the complete unfiltered stock and adapter test logs."""
from pathlib import Path
import hashlib
import calls, public
import join
import json
import os
import re
import subprocess as sp
import sys

ARGS = ['cargo','test','--profile','host-dev','--locked','--offline','--no-fail-fast','-p',
        'exact-explore-engine','--','--test-threads=1','--show-output']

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
    guard=calls.audit(work)
    report=json.loads((work/'differential.json').read_text())
    assert hashlib.sha256((work/'ee.lsrk').read_bytes()).hexdigest()==report['rung1']['source_sha256']
    assert (work/'ee.lsrk').read_text()==join.source()
    assert (work/'fields.lsrk').read_bytes()==Path('fields.lsrk').read_bytes()
    assert report['rung1']['fields_sha256']==hashlib.sha256(Path('fields.lsrk').read_bytes()).hexdigest()
    assert hashlib.sha256(join.cases().encode()).hexdigest()==report['oracle']['sha256']
    import sample
    files=json.loads((work/'samples.json').read_text())
    assert files.keys()==sample.tests.keys()
    samples=[]
    for name, saved in files.items():
        assert saved['sha256']==sample.signature(name),name
        assert len(saved['samples'])==8
        assert re.fullmatch('[0-9a-f]{40}',saved['compiler_pin'])
        for row in saved['samples']:
            assert row['file']==name+'.lsrk'
            assert row['result']=='refused' or (row['result']=='SURVIVED' and row['reason'])
            samples.append(row)
    refused=sum(r['result']=='refused' for r in samples)
    report['kmutate']=dict(command='python3 oracle/sample.py run',seed=1,per_file=8,
                           refused=refused,equivalent=len(samples)-refused,files=files)
    for src in Path('oracle/adapter').glob('*.rs'):
        assert src.read_bytes()==(work/'workspace/explore-engine/src'/src.name).read_bytes()
    for src in (rust/'explore-engine').rglob('*'):
        if not src.is_file(): continue
        rel=src.relative_to(rust)
        if 'tests' in rel.parts or src.name=='tests.rs' or src.suffix!='.rs':
            assert src.read_bytes()==(work/'workspace'/rel).read_bytes()
    same=stock['tests_sha256']==adapter['tests_sha256'] and stock['suites']==adapter['suites']>0 and stock['diagnostics']==adapter['diagnostics']
    dependent=[]
    metadata=json.loads(sp.check_output(['cargo','metadata','--offline','--locked','--no-deps','--format-version=1'],cwd=rust))
    for p in metadata['packages']:
        if any(d['name']=='exact-explore-engine' for d in p['dependencies']):
            dependent.append(p['name'])
    report['rung3']=dict(call_guard=guard,public_probe=public.audit(work),commands=['python3 oracle/adapter/install.py','cargo metadata --offline --locked --no-deps --format-version=1'],
                        reference=stock,adapter=adapter,same_named_outcomes=same,dependent_packages=dependent,
                        attained=bool(same and dependent and not stock['exit'] and not adapter['exit']))
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    for name,result in [('reference',stock),('adapter',adapter)]:
        print(name,result,flush=True)
    print('Matching named outcomes:',same,'Dependents:',dependent)
    return int(bool(stock['exit'] or adapter['exit'] or not same or not dependent))

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'ee_sessions'
    rust=Path(os.environ['RUST_TREE']).resolve()
    if 'suites' in sys.argv:
        os.environ.update(K_DIR=str(work),K_BINDINGS=str(calls.instrument(work)))
        sp.run([sys.executable,'oracle/adapter/install.py'],check=True)
        for path,name in [(rust,'reference'),(work/'workspace','adapter')]:
            status=suite(path,work/(name+'.log'))
            (work/(name+'.status')).write_text(str(status))
            print(name,'Cargo exit',status,flush=True)
        public.replay(work)
    else:
        rows=[summary(path,work/(name+'.log'),int((work/(name+'.status')).read_text()))
              for path,name in [(rust,'reference'),(work/'workspace','adapter')]]
        sys.exit(record(work,rust,*rows))
