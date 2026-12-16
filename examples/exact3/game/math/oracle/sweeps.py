"""Reuse only a sweep whose compiler and complete input digest still match."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
pin = os.environ['GM_PIN']
oracle = root/'oracle'
archive = oracle/'sweeps.json'
vendor = [str(f.relative_to(root)) for f in sorted((root/'vendor').rglob('*')) if f.is_file()]
fast = 'bash oracle/assembly.sh fast'
slow = 'bash oracle/assembly.sh native'
args = ['kmutate','shaders/assembly.lsrk','--root','.','--max','40','--jobs','2',
        '--fast', fast,'--run', slow]


def digest(files, outputs=()):
    # Paths are relative. In particular, fixtures.lsrk contains every
    # joined byte of K, tests and embedded answers used by mutate.py.
    paths = [(name,root/name) for name in vendor+files]
    paths.extend(('generated/'+name,Path(name)) for name in outputs)
    return {name:sha256(p.read_bytes()).hexdigest() for name,p in paths}


def assembly_inputs():
    files = ['build.sh','types.lsrk','shader_fns.lsrk','shaders/expand.lsrk',
             'shaders/definitions.lsrk','windows.lsrk','shaders/assembly.lsrk',
             'oracle/assembly.sh','oracle/assembly.mjs','oracle/assembly-bytes.lsrk',
             'tests/assembly.lsrk','mutation-survivors.tsv']
    return dict(pin=pin,command=args,hashes=digest(files))


def sample(path):
    def key(r):
        return tuple(r[k] for k in ('file','line','was','became'))
    with (root/'mutation-survivors.tsv').open() as f:
        equivalent = {key(r) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip()}
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==40
    for r in rows:
        assert r['file']==args[1] and r['result'] in ('refused','SURVIVED'),r
        if r['result']=='SURVIVED':
            assert key(r) in equivalent, r
    return dict(inputs=assembly_inputs(),seeded=len(rows),
                refused=sum(r['result']=='refused' for r in rows),
                equivalent=[key(r) for r in rows if r['result']=='SURVIVED'])


def named_inputs():
    return dict(pin=pin,hashes=digest(['oracle/mutate.py','oracle/replay-wasm.mjs'],
        ['fixtures.lsrk']+[s+'.bin' for s in ('norm','mix','roots','cases','scalars')]))


def run():
    saved=json.loads(archive.read_text()) if archive.exists() else {}
    batch=saved.get('assembly',{})
    named=saved.get('named',{})
    fresh=os.environ.get('GM_RESWEEP')=='1'
    if fresh or batch.get('inputs')!=assembly_inputs():
        report=Path.cwd()/'assembly-sweep.tsv'
        code=subprocess.run([*args,'--out',str(report)],cwd=root,stdout=sys.stderr).returncode
        assert code in (0,1),code
        batch=sample(report)
        assert code==int(bool(batch['equivalent']))
    else:
        print('Verified assembly sweep inputs',file=sys.stderr)
    assert batch['refused']+len(batch['equivalent'])==batch['seeded']==40
    inputs=named_inputs()
    if fresh or named.get('inputs')!=inputs:
        proc=subprocess.run([sys.executable,str(oracle/'mutate.py')],check=True,
                            capture_output=False,stdout=subprocess.PIPE,text=True)
        rows={key:json.loads(data) for key,data in
              (line.split(' ',1) for line in proc.stdout.splitlines())}
        control=rows.pop('control')
        assert rows==json.loads(Path('mutations.json').read_text())
        named=dict(inputs=inputs,control=control,refused=rows)
    else:
        print('Verified named sweep inputs',file=sys.stderr)
    assert len(named['refused'])>=101 and all('failed' in v for v in named['refused'].values())
    print('control',json.dumps(named['control']))
    for key,answer in named['refused'].items():
        print(key,json.dumps(answer))
    Path('mutations.json').write_text(json.dumps(named['refused']))
    Path('sweeps.json').write_text(json.dumps(dict(assembly=batch,named=named),indent=2)+'\n')


if __name__=='__main__':
    run()
