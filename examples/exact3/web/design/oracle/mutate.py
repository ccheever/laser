"""Reuse exact samples across compiler updates, recording each original pin."""
from stage import root, work
import csv, hashlib, json, os, subprocess

out=root/'oracle/mutations'
manifest=out/'inputs.json'

def files():
    # Record-only siblings are included with the implementation under test.
    return sorted(p for p in root.glob('*.lsrk') if 'fn ' in p.read_text())

earlier={'errors','imports','policy','retained','session','sources','styles','verdict'}
def fingerprint(p,pin):

    oracle=root/'oracle'
    tests=[t for t in (root/'vendor').rglob('*') if t.is_file()]
    tests.extend([oracle/'replay.py',oracle/'stage.py',root/'design_rows.lsrk'])
    if p.stem in ('storage','scripts','lookup'):
        tests.extend([oracle/'audit_routes.lsrk',root/'scripts.lsrk'])
    if p.stem in ('storage','scripts','payload'):
        tests.append(oracle/('audit_'+p.name))
    if p.stem in ('lookup','range'):
        tests.append(oracle/('audit_'+p.name))
    if p.stem=='scripts': tests.append(oracle/'index_limit.py')
    if p.stem=='storage': tests.append(oracle/'capacity.py')
    if p.stem in earlier:
        tests.extend([oracle/'focused.py',oracle/'mutate.py'])
        if p.stem in ('errors','policy','verdict'): tests.append(root/'retained.lsrk')
        extra=oracle/('audit_'+p.name)
        if extra.exists(): tests.append(extra)
    if p.name=='errors.lsrk':
        tests.extend([oracle/'errors.lsrk',oracle/'vectors.tsv',oracle/'shape.tsv'])
    elif p.name in ('imports.lsrk','styles.lsrk'):
        tests.extend([root/'design_rows.lsrk',oracle/p.name])
    else:
        tests.extend(t for t in oracle.glob('*.lsrk') if not t.name.startswith('audit_') and t.name not in ('imports.lsrk','styles.lsrk','errors.lsrk'))
        tests.extend(oracle.glob('*.tsv'))
        tests.extend([oracle/'guards.py',oracle/'shape.py'])
    h=hashlib.sha256(pin.encode())
    if p.stem=='payload':
        from stage import shared_json
        for f in shared_json(): h.update(f.name.encode()+b'\0'+f.read_bytes()+b'\0')
    for t in [p,*sorted(tests)]:
        h.update(str(t.relative_to(root)).encode()+b'\0'+t.read_bytes()+b'\0')
    return h.hexdigest()

def receipt(p,pin,fast=False):
    tsv=out/(p.stem+'.tsv')
    result=dict(pin=pin,inputs_sha256=fingerprint(p,pin),sample_sha256=hashlib.sha256(tsv.read_bytes()).hexdigest())

    if fast:
        result['fast_sha256']=hashlib.sha256((root/'oracle/fast.py').read_bytes()).hexdigest()
    return result

def record(info):
    manifest.write_text(json.dumps(info,indent=2,sort_keys=True)+'\n')

def sample(paths):
    env=dict(os.environ,WEB_TYPES=str(root.parent/'types.lsrk'))
    info=json.loads(manifest.read_text()) if manifest.exists() else {}
    out.mkdir(exist_ok=True)
    for p in paths:
        dest=work/(p.stem+'.tsv')
        prev=info.get(p.name)
        if prev and prev['pin']==os.environ['K_PIN'] and (out/dest.name).exists() and prev==receipt(p,prev['pin'],'fast_sha256' in prev):
            print('retained',p.name,prev['pin'],flush=True)
            continue
        dest.unlink(missing_ok=True)
        command=['kmutate',p.name,'--root','.','--max','40','--run','./check.sh replay','--out']
        if p.stem=='storage': command[-2]='python3 -B oracle/capacity.py && ./check.sh replay'
        fast=p.stem in ('storage','scripts','lookup','range','payload')
        if p.stem in earlier:
            command[2:2]=['--fast','python3 -B oracle/focused.py '+p.stem]
        if fast:
            first='python3 -B oracle/index_limit.py && ' if p.stem=='scripts' else ''
            command[2:2]=['--fast',first+'python3 -B oracle/fast.py '+p.stem]
        command[-2]='export CARGO_TARGET_DIR="$PWD/target" TMPDIR="$PWD"; '+command[-2]
        command[2:2]=['--jobs','2']
        proc=subprocess.run([*command,dest],cwd=root,env=env)
        assert proc.returncode in [0,1] and dest.exists()
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert rows and all(r["result"] in ("refused","SURVIVED") for r in rows),rows
        (out/dest.name).write_bytes(dest.read_bytes())
        info[p.name]=receipt(p,os.environ['K_PIN'],fast)
        record(info)
        print(p.name,len(rows),sum(r['result']=='refused' for r in rows),flush=True)

def results():
    counts={}
    def key(r): return tuple(r[k] for k in ('file','line','was','became'))
    with (root/'mutation-survivors.tsv').open() as f:
        reasons={key(r):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
    seen=set()
    info=json.loads(manifest.read_text())
    for p in files():
        tsv=out/(p.stem+'.tsv')
        prev=info[p.name]
        assert prev==receipt(p,prev['pin'],'fast_sha256' in prev),f'Stale mutation results for {p.name}'
        rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
        assert rows and all(r['file']==p.name for r in rows)
        survived=[key(r) for r in rows if r['result']=='SURVIVED']
        for fault in survived:
            assert fault not in seen and reasons.get(fault),fault
            seen.add(fault)
        counts[p.name]=dict(equivalent=len(survived),fast='fast_sha256' in prev,tried=len(rows),refused=sum(r['result']=='refused' for r in rows),
                            pin=prev['pin'],output=str(tsv.relative_to(root)))
    assert seen==set(reasons),set(reasons)-seen
    return counts

if __name__=='__main__':
    import sys
    sample([root/name for name in sys.argv[1:]])
