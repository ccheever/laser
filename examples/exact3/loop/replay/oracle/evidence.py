"""Scope, pins, runtime witnesses and coverage totals for the group."""
from pathlib import Path
import csv, hashlib, json, os, platform, re

def metadata(c):
    pin=c.run(['git','rev-parse','HEAD'],cwd=c.tree).strip() if (c.tree/'.git').exists() else os.environ['EXACT3_PIN']
    assert pin=='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'
    rustc=c.run(['rustc','--version']).strip()
    assert rustc.startswith('rustc '+re.search(r'channel\s*=\s*"([^"]+)"',(c.tree/'rust-toolchain.toml').read_text())[1]+' ')
    cmd=['cargo','metadata','--offline','--locked','--format-version','1','--no-deps']
    packages=json.loads(c.run(cmd,cwd=c.tree))['packages']
    deps=[p['name'] for p in packages if any(d['name']=='exact-loop' for d in p['dependencies'])]
    assert not deps and any(p['name']=='exact-loop' for p in packages)
    snapshot=max(p.name for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    vendored={}
    for p in sorted(Path('vendor/base').glob('*.lsrk')):
        assert p.read_bytes()==(Path('../../base/snapshot')/snapshot/p.name).read_bytes(),p
        vendored[p.name]=hashlib.sha256(p.read_bytes()).hexdigest()
    common=hashlib.sha256(Path('../types.lsrk').read_bytes()).hexdigest()
    assert common in Path('../PLAN.md').read_text()
    return dict(host=platform.platform(),exact3=pin,laser=c.run([c.laser,'--version']).strip(),
                rustc=rustc,group='replay',passed=False,types=common,base=snapshot,modules=vendored,
                workspace=dict(command=' '.join(cmd),packages=len(packages),dependents=deps))

def witness(c,log,trace='witness.txt'):
    tests=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|FAILED)$',log,re.M))
    assert len(tests)==39
    calls={t:set() for t in tests}
    for line in (c.work/trace).read_text().splitlines():
        test,api=line.rsplit(' ',1)
        if test in calls:
            calls[test].add(api)
    grouped={}
    for prefix in c.cases:
        subset={k:sorted(v) for k,v in calls.items() if k.startswith(prefix)}
        assert subset
        grouped[prefix]=dict(executed=len(subset),reached=sum(bool(v) for v in subset.values()),
                             missed=sorted(k for k,v in subset.items() if not v))
    (Path('oracle')/'calls.tsv').write_text('case\tbindings\n'+''.join(
        t+'\t'+(','.join(sorted(calls[t])) or '-')+'\n' for t in sorted(tests)))
    return grouped

def finish(c,report):
    rows=list(csv.DictReader(open('coverage.csv')))
    group=next(line for line in Path('../GROUPS.tsv').read_text().splitlines() if line.startswith('replay\t'))
    assert set(group.split('\t')[1].split(','))=={r['rust_path'] for r in rows} and len(rows)==5
    counts={str(i):dict(files=0,lines=0) for i in range(5)}
    report['original_tests']={}
    for row in rows:
        p=c.tree/row['rust_path']
        n=len(p.read_bytes().splitlines())
        assert n==int(row['rust_lines'])
        assert int(row['rung'])<=2
        if row['kind']=='test':
            report['original_tests'][row['rust_path']]=hashlib.sha256(p.read_bytes()).hexdigest()
            for folder in ('stock','capture','examples'):
                assert (c.work/folder/row['rust_path']).read_bytes()==p.read_bytes()
            key=c.cases[int(p.name=='hourly_timings.rs')]
            reached=report['rung3']['witness'][key]
            if row['status']=='replayed':
                assert reached['reached']==reached['executed'],row
        entry=counts[row['rung']]
        entry['files']+=1
        entry['lines']+=n
    report['coverage']=counts
    for run,count in [(report['capture'],41),(report['stock'],39),(report['rung3']['adapter'],39)]:
        assert run['passed']+len(run['failures'])==count
        assert bool(run['exit'])==bool(run['failures'])
        assert run['failures']==report['stock']['failures']
    names=set(re.findall(r'pub fn lo_replay_(\w+)\(',(c.stage/'abi/replay.rs').read_text()))
    assert len(names)>=25 and names==set(report['rung3']['disabled'])==set(report['rung3']['poisoned'])
    assert report['generated']['per_entry']>=1000000
    assert report['joined_subset']['passed']==1
    assert report['policy']['overlay']['passed']==5
    assert report['rung2']['passed']+report['rung2']['supplemental']['passed']==185
    assert report['rung2']['sweep']['sampled']==50  # unchanged 10 x 5
    additional=report['rung2']['additional']
    assert sum(v['sampled'] for v in additional.values())==62
    assert set(additional)=={'readings.lsrk','selection.lsrk','views.lsrk','simulate.lsrk','projection.lsrk'}
    assert len(report['profiles'])==4
    assert len(report['rung2']['mutations'])==12
    assert report['laser']==c.run([c.laser,'--version']).strip()
    report['passed']=True
