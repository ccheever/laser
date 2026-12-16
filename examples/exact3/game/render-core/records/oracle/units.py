"""File-local K checks and mutation receipts. Do not rebuild Cargo in a sweep."""
import csv, hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

group = Path.cwd()
root = Path(os.getenv('RECORDS_CRATE', group.parent))
sys.path.insert(0, str(root/'oracle'))
from test_report import OPTIONS, validate
from providers import index_data, pose_math
from join import sources, linked_source

pin = os.getenv('K_PIN') or os.environ['LASER_PIN']
target = Path(os.environ['CARGO_TARGET_DIR'])
oracle = group/'oracle'
runner = root/'oracle/schedule/wasm.js'
laser = os.environ['LASER']
original = (oracle/'legacy.order').read_text().splitlines()
units = [p.stem for p in sources(group) if p.name not in original]

def source(name):
    test = oracle/'units'/f'{name}.lsrk'
    parts = []
    for dep in re.findall(r'^// include (.+)$',test.read_text(),re.M):
        if dep == 'schema': parts.append((root/'types.lsrk').read_text())
        elif dep == 'providers': parts.extend([index_data(),pose_math(True,True)])
        elif dep.startswith("../shared/"): parts.append(linked_source(root/dep[3:]))
        else: parts.append((group/dep).read_text())
    parts.extend([(group/f'{name}.lsrk').read_text(), test.read_text()])
    return re.sub('^from .*','','\n'.join(parts),flags=re.M)

def digest(name):
    h=hashlib.sha256(source(name).encode())
    for path in [Path(__file__),runner,root/'oracle/test_report.py',root/'oracle/providers.py',
                 root/'oracle/join.py',*sorted((root/'vendor').rglob('*.lsrk'))]:
        h.update(hashlib.sha256(path.read_bytes()).digest())
    h.update(pin.encode())
    return h.hexdigest()

def run(name, mode):
    with tempfile.TemporaryDirectory(dir=target) as temp:
        work=Path(temp)
        (work/'tests.lsrk').write_text(source(name))
        def call(*args):
            try:
                return subprocess.check_output(args,cwd=work,text=True,timeout=8 if args[0]=='node' else None)
            except subprocess.CalledProcessError as e:
                sys.exit(e.output[-2000:] or str(e))
        if mode!='fast':
            count=validate(call(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
        if mode!='native':
            call(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
            wasm=int(call('node',runner))
            if mode!='fast':
                assert count==wasm
                return dict(native=count, wasm=wasm, native_arms=3)

def receipt(name):
    data=oracle/'units'/f'{name}.tsv'
    with data.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in rows)
    with (group/'mutation-survivors.tsv').open() as f:
        allowed=[r for r in csv.DictReader(f,delimiter='\t') if r['file']==name+'.lsrk' and r['reason']]
    def key(row): return tuple(row[k] for k in ('line','was','became'))
    survivors=[key(r) for r in rows if r['result']=='SURVIVED']
    assert sorted(survivors)==sorted(map(key,allowed)),survivors
    return dict(compiler=pin,sha256=digest(name),results_sha256=hashlib.sha256(data.read_bytes()).hexdigest(),
                tried=len(rows),equivalent=len(survivors),refused=len(rows)-len(survivors))

def sweep(name):
    work=Path(tempfile.mkdtemp(prefix='records-'+name+'.',dir=target))
    print('Mutation logs in',work,flush=True)
    env=dict(os.environ,RECORDS_CRATE=str(root),TMPDIR=str(work))
    cmd='if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/units.py '
    path=oracle/'units'/f'{name}.tsv'
    sha=digest(name)
    with (work/'run.log').open('w') as log:
        p=subprocess.run(['kmutate',name+'.lsrk','--root','.','--max','40','--jobs','2',
                          '--fast',cmd+'fast '+name,'--run',cmd+'native '+name,
                          '--out',work/path.name],env=env,stdout=log,stderr=subprocess.STDOUT)
    assert sha==digest(name)
    if not (work/path.name).is_file(): sys.exit((work/'run.log').read_text()[-1800:])
    shutil.copyfile(work/path.name,path)
    data=receipt(name)
    assert p.returncode==int(data['equivalent']>0),p.returncode
    path.with_suffix('.json').write_text(json.dumps(data,indent=2)+'\n')
    print(data)

def legacy():
    # Recreate the exact source list used for the original six-file sweep.
    # Its unchanged digest includes the old script and all of its inputs.
    with tempfile.TemporaryDirectory(dir=target) as temp:
        work=Path(temp)
        (work/'oracle').mkdir()
        for name in original: shutil.copyfile(group/name,work/name)
        shutil.copyfile(oracle/'legacy.order',work/'sources.order')
        for name in ('sweep.py','replay.lsrk','vectors.txt','kmutate.tsv','sweep.sha256'):
            shutil.copyfile(oracle/name,work/'oracle'/name)
        with (group/'mutation-survivors.tsv').open() as f:
            lines=[line for line in f if line.startswith('file\t') or line.split('\t')[0] in original]
        (work/'mutation-survivors.tsv').write_text(''.join(lines))
        subprocess.run([sys.executable,'oracle/sweep.py','audit'],cwd=work,
                       env=dict(os.environ,RECORDS_CRATE=str(root)),check=True)

if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='check':
        legacy()
        results={}
        for unit in units:
            result=receipt(unit)
            assert result==json.loads((oracle/'units'/f'{unit}.json').read_text()),'rerun ./check.sh sweep '+unit
            results[unit]=dict(sweep=result,**run(unit,'check'))
        path=group/'evidence.json'
        doc=json.loads(path.read_text())
        doc['rungs']['2']['file_tests']=results
        path.write_text(json.dumps(doc,indent=2)+'\n')
    else:
        unit=sys.argv[2]
        assert unit in units,unit
        if mode=='sweep': sweep(unit)
        else: run(unit,mode)
