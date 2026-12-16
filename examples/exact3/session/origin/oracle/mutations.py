import hashlib, os, subprocess, json, tempfile, sys
from pathlib import Path
from render import replay
from stage import assemble

def mutant():
    env=os.environ
    with tempfile.TemporaryDirectory(dir=env['TMPDIR']) as d:
        w=Path(d)
        (w/'mutant.lsrk').write_text(assemble(w)+replay())
        r=subprocess.run([env['LASER'],'test','mutant.lsrk','--json'],cwd=w,text=True,stdout=subprocess.PIPE)
        result=json.loads(r.stdout)
        assert r.returncode==0 and result['ok'] and result['passed']>0 and result['entries'][0]['status']=='complete'

def sample(work,names):
    env=dict(os.environ,SES_ORIGIN_GROUPS=str(Path('..').resolve()))
    for name in names:
        cmd=['kmutate',name+'.lsrk','--root','.','--max','3','--run','./check.sh mutant','--timeout','900','--out',str(work/(name+'.tsv'))]
        (work/(name+'.tsv')).unlink(missing_ok=True)
        print(' '.join(cmd),flush=True)
        r=subprocess.run(cmd,env=env,capture_output=True,text=True)
        (work/(name+'.log')).write_text(r.stdout+r.stderr)
        print(r.returncode,r.stdout[-650:],r.stderr[-500:],flush=True)
        assert r.returncode in (0,1) and (work/(name+'.tsv')).is_file(),name

if __name__=='__main__':
    if sys.argv[1:] == ['mutant']: mutant()
    else: sample(Path(os.environ['TMPDIR']),sys.argv[1:])


def keys(pin):
    """Hash the actual test bodies and rendered inputs for each owner."""
    import re
    tests=replay()
    shared=hashlib.sha256(pin.encode())
    parent=Path(os.environ.get('SES_ORIGIN_GROUPS','..'))
    shared.update((parent/'types.lsrk').read_bytes())
    for p in sorted(Path('vendor').rglob('*')):
        if p.is_file():
            shared.update(str(p).encode()+b'\0'+p.read_bytes()+b'\0')
    bodies=re.split(r'(?=^(?:pub )?fn )',tests,flags=re.M)
    result={}
    for p in [*sorted(Path('.').glob('*.lsrk')),Path('oracle/sentences.lsrk')]:
        functions=re.findall(r'^(?:pub )?fn (ses_origin_\w+)\(',p.read_text(),re.M)
        if not functions: continue
        token=shared.copy()
        token.update(p.read_bytes())
        for provider in re.findall(r'^from "([^"]+)" import',p.read_text(),re.M):
            if Path(provider).is_file():
                token.update(Path(provider).read_bytes())
        for body in bodies:
            if any(name+'(' in body for name in functions):
                token.update(body.encode())
        result[str(p.with_suffix(""))]=dict(compiler=pin,sha256=token.hexdigest())
    return result

def sweep(work,pin):
    cache=Path('oracle/mutation-pins.json')
    pins=json.loads(cache.read_text()) if cache.is_file() else {}
    current=keys(pin)
    previous=Path('mutations.tsv').read_text().splitlines(True) if Path('mutations.tsv').exists() else []
    fresh=[]
    for name,identity in current.items():
        (work/name).parent.mkdir(parents=True,exist_ok=True)
        trials=[s for s in previous if s.startswith(name+'.lsrk\t')]
        digest=hashlib.sha256(''.join(trials).encode()).hexdigest()
        if len(trials)==3 and all('\trefused\t' in t for t in trials) and pins.get(name)==dict(identity,trials=digest):
            (work/(name+'.tsv')).write_text(previous[0]+''.join(trials))
        else:
            fresh.append(name)
    sample(work,fresh)
    result=summarize(work,list(current))
    save_keys(current)
    result.update(swept=fresh,retained=[n for n in current if n not in fresh],inputs=current)
    return result

def save_keys(current):
    rows=Path('mutations.tsv').read_text().splitlines(True)
    for name,identity in current.items():
        trials=''.join(s for s in rows if s.startswith(name+'.lsrk\t'))
        identity['trials']=hashlib.sha256(trials.encode()).hexdigest()
    Path('oracle/mutation-pins.json').write_text(json.dumps(current,indent=2)+'\n')

def summarize(work,names):
    import csv
    data=[]
    for name in names:
        with (work/(name+'.tsv')).open() as f:
            trials=list(csv.DictReader(f,delimiter='\t'))
            lines=Path(name+'.lsrk').read_text().splitlines()
            assert len(trials)==3 and all(row['source']==lines[int(row['line'])-1].strip() for row in trials),name
            data.extend(trials)
    Path('mutations.tsv').write_text('\t'.join(data[0])+'\n'+''.join('\t'.join(row.values())+'\n' for row in data))
    return dict(command="kmutate FILE.lsrk --root . --max 3 --run './check.sh mutant' --timeout 900",
                files=names,total=len(data),refused=sum(r['result']=='refused' for r in data),
                ok=len(data)==3*len(names) and all(row['result']=='refused' for row in data))
