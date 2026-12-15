"""Run per-module mutant checks against every replay reaching that module."""
import csv
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re,tempfile
import schedule,arm,edge

def replay(name,root,laser,run):
    if name in ['fixture.lsrk','debug.lsrk','location.lsrk']:
        import fixture
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            return fixture.replay(Path(tmp),laser,run,mutating=True)
    tests=arm.replay()+edge.replay()+Path('oracle/private.lsrk').read_text()+schedule.cases()
    # Constants as well as functions can be mutated. Propagate users to a fixed point.
    symbols=re.compile(r'\b(?:ai_|AI_)[A-Za-z_0-9]+')
    header=re.compile(r'^(?:pub )?(?:fn|const) (\w+)',re.M)
    dirty=set(header.findall(Path(name).read_text()))
    source=''.join(Path(n).read_text()+'\n' for n in Path('order').read_text().splitlines())
    if name in ('worker_commands.lsrk','worker_haptics.lsrk'):
        # These two files form a closed subgraph with their FIFO tests.
        source=''.join(Path(n).read_text()+'\n' for n in ['worker_commands.lsrk','worker_haptics.lsrk'])
    parts=re.split(r'(?m)(?=^(?:pub )?fn )',source)
    while True:
        extra=set()
        for f in parts:
            m=header.match(f)
            if m and dirty.intersection(symbols.findall(f)): extra.add(m[1])
        if extra<=dirty: break
        dirty.update(extra)
    cases=[t for t in re.split(r'(?m)(?=^pub fn test_)',tests) if dirty.intersection(symbols.findall(t))]
    assert cases
    with tempfile.TemporaryDirectory(dir=root) as d:
        path=Path(d)/'fault.lsrk'
        path.write_text(source+''.join(cases))
        module=path.with_suffix('.wasm')
        run(laser,'build',path,'--lean','--dev','--target=wasm32','-o',module)
        count=int(run('node','oracle/wasm.js',module).split()[0])
        assert count==len(cases)

def assess(path,name):
    rows=list(csv.DictReader(path.open(),delimiter='\t'))
    assert rows
    lines=Path(name).read_text().splitlines()
    equivalents=0
    for row in rows:
        assert row['file']==name and lines[int(row['line'])-1].strip()==row['source'].strip(),row
        if row['result']=='refused': continue
        # The comparison following the closing bracket cannot see a zero
        # cursor. Match the entire site, including the operation and source.
        if (row['result']=='SURVIVED' and name=='debug.lsrk' and
            row['line']=='74' and row['source'].strip()=='if p<0: return p' and
            (row['was'],row['became'])==('<','<=') and
            'debug.lsrk\t74\tp<0 to p<=0\tequivalent\t' in Path('mutation-survivors.tsv').read_text()):
            equivalents+=1
        else: raise AssertionError(row)
    return dict(tried=len(rows),refused=len(rows)-equivalents,equivalent=equivalents)

def seeds(root,run):
    names=[n for n in Path('order').read_text().splitlines() if not n.startswith('vendor/')]
    names+=['fixture.lsrk','debug.lsrk','location.lsrk']
    def sample(name):
        path=root/(name+'.tsv')
        limit=[] if name in ('worker_commands.lsrk','worker_haptics.lsrk') else ['--max','4']
        print(run('kmutate',name,'--root','.','--run','./check.sh mutant '+name,
                  *limit,'--seed','1','--out',path,allow_survivors=True),flush=True)
        return name,assess(path,name)
    # Each job mutates an independent copy. The Cargo phase runs afterwards.
    with ThreadPoolExecutor(max_workers=3) as pool:
        return dict(pool.map(sample,names))
