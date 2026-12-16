"""Use the same admitted inputs for both the isolated replays and the Cargo join."""
from pathlib import Path
import json
import subprocess
import sys
import fixtures
import registration
from adapter.suites import run_all


def verify(work, laser, name):
    proof = {}
    for target in ['native64','wasm32']:
        proc = subprocess.run([laser,'verify',name,'--lean','--target='+target,'--json'],
                              cwd=work,stdout=subprocess.PIPE)
        (work/f'{name}-{target}.json').write_bytes(proc.stdout)
        proc.check_returncode()
        r=json.loads(proc.stdout)
        assert r['ok'] and r['verification_mode']=='lean4' and r['lean_certify_ok']
        proof[target]=dict(approved=r['lean_approved_sites'],residual=r['lean_total_sites']-r['lean_approved_sites'])
    return proof


def wasm(work,laser,stem,count):
    subprocess.run([laser,'build',stem+'.lsrk','--lean','--release','--target=wasm32','-o',stem+'.wasm'],
                   cwd=work,check=True,stdout=subprocess.DEVNULL)
    n=int(subprocess.check_output(['node',Path('oracle/wasm.mjs').resolve(),stem],cwd=work))
    assert n==count
    return n


def replay(work, laser, parts):
    for name,source in parts.items():
        (work/name).write_text(source)
    p=subprocess.run([laser,'test',*parts,'--json'],cwd=work,stdout=subprocess.PIPE)
    (work/(next(iter(parts))+'.tests.json')).write_bytes(p.stdout)
    p.check_returncode()
    report=json.loads(p.stdout)
    assert report['ok'] and report['test_report_version']==2 and not report['entry_errors']
    assert [e['path'] for e in report['entries']]==list(parts)
    result={}
    for entry in report['entries']:
        name=entry['path']
        assert entry['status']=='complete' and all(t['status']=='passed' for t in entry['tests'])
        count=len(entry['tests'])
        assert count==parts[name].count('pub fn test_gc_integration_')>0
        result[name]=dict(passed=count,lean=verify(work,laser,name),wasm=wasm(work,laser,Path(name).stem,count))
    assert sum(x['passed'] for x in result.values())==report['passed']
    return result


def recorded(work,name):
    import hashlib
    import os
    import re
    cache=json.loads(Path('oracle/manual.json').read_text())
    pin=re.search(r'git=([a-f0-9]{40})',subprocess.check_output([os.environ['LASER'],'--version'],text=True))[1]
    return cache['pin']==pin and hashlib.sha256((work/name).read_bytes()).hexdigest()==cache['inputs'][name]


def mutations(work,laser,parts):
    changes=[
        ('test.lsrk','fn exact_lerp (a','fn exact_Lerp (a'),
        ('fixture.lsrk','b"rang"','b"ring"'),
        ('fixture.lsrk','slot: b, n: 3','slot: b, n: 2'),
        ('fixture.lsrk','purpose: b"dodge"','purpose: b"aim"'),
        ('prefix.lsrk','i*%7','i*%6'),
        ('prefix.lsrk','i>>8','i>>7'),
        ('registered.lsrk','if seen[key]==program','if seen[key]!=program'),
        ('registered.lsrk','held!=(miri|2)','held!=miri'),
        ('registered.lsrk','if held==0 and source[i]==0','if held!=0 and source[i]==0'),
    ]
    rejected=[]
    for name,old,new in changes:
        assert parts[name].count(old)==1,old
        if recorded(work,name) and [name,old,new] in json.loads(Path('oracle/manual.json').read_text())['refused']:
            rejected.append([name,old,new])
            continue
        (work/'mutant.lsrk').write_text(parts[name].replace(old,new))
        p=subprocess.run([laser,'test','mutant.lsrk','--json'],cwd=work,stdout=subprocess.PIPE)
        r=json.loads(p.stdout)
        assert p.returncode==1 and not r['ok'] and r['failed'] and not r['entry_errors'],(old,r['failures'][:1])
        rejected.append([name,old,new])
    return rejected


def run(work,game,core,flags,prelude,laser):
    vectors=fixtures.capture(game,work,flags)
    assert vectors==Path('oracle/games.tsv').read_text()
    lists=fixtures.lists(game,work,flags,prelude,laser)
    assert lists==Path('oracle/lists.tsv').read_text()
    generated={}
    for line in subprocess.check_output(['./lists','generated','1000000'],cwd=work,text=True).splitlines():
        tag,record,*values=line.split()
        counts=list(map(int,values))
        assert tag=='generated' and sum(counts)>=1000000 and min(counts)>0
        generated[record]=dict(zip(['ok','end','invalid','size','value'],counts))
    assert set(generated)=={'false','true'}
    print('Checking joined providers',flush=True)
    subprocess.run([sys.executable,core/'oracle/join.py',work],cwd=work,check=True)
    joined=verify(work,laser,'joined.lsrk')
    print('Checking Rust suites',flush=True)
    runs=run_all(game,work)
    cases=registration.capture(game,work/'stock-development.log',work)
    other=registration.capture(work/'integrated/game',work/'adapter-development.log',work)
    assert cases==other
    expected=[c['bad'] for c in cases]
    assert expected==json.loads(Path('oracle/registration.json').read_text())
    parts={'fixture.lsrk':fixtures.join(prelude,core)+'\n'.join(fixtures.generate(vectors)),
           'prefix.lsrk':prelude+'\n'.join(fixtures.prefix(lists)),
           'registered.lsrk':'\n'.join(registration.generate(cases))}
    results=replay(work,laser,parts)
    parts['test.lsrk']=(work/'test.lsrk').read_text()
    refused=mutations(work,laser,parts)
    return dict(generated_lists=generated,joined=joined,source_count=len(json.loads((work/'sources.json').read_text())),
                commands=['./lists generated 1000000','python3 ../oracle/join.py WORK','laser verify FILE --lean --target=TARGET --json',
                          'laser test fixture.lsrk prefix.lsrk registered.lsrk --json',
                          'laser build FILE --lean --release --target=wasm32 -o STEM.wasm','node oracle/wasm.mjs STEM'],
                registration=expected,full_lists=[r for r in lists.splitlines() if not r.startswith('prefix')],
                tests=results,mutations=refused),runs
