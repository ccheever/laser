"""Retain a completed sweep only while the tested program and oracle match."""
import hashlib,json,os,subprocess
from pathlib import Path
from bootstrap import w

def identity():
    paths=['order',*Path('order').read_text().splitlines(),'../types.lsrk','vendor/base/text.lsrk']
    paths+=['oracle/'+p for p in ('mutant.py','join.py','state.py','audit.lsrk','state.lsrk','replay.py',
        'vectors.jsonl.xz','vectors.sha256','hooks.txt','wasm.js','wide_tests.py','mutations.py')]
    return {name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in paths}

def mutations():
    env=dict(os.environ,SEED_TYPES=str(Path('../types.lsrk').resolve()))
    key=identity()
    saved=w/'sweep.json'
    if saved.exists():
        old=json.loads(saved.read_text())
        if old['inputs']==key:
            print('Using completed mutation sweep on',old['compiler'],flush=True)
            return old
    result={}
    for source in reversed(Path('order').read_text().splitlines()):
        output=w/(source+'.tsv')
        output.unlink(missing_ok=True)
        cmd=['kmutate',source,'--root','.','--timeout','90','--jobs','2','--out',output,'--run','python3 -B oracle/mutant.py']
        with (w/(source+'.log')).open('w') as log:
            r=subprocess.run(cmd,env=env,stdout=log,stderr=subprocess.STDOUT)
        if not output.exists(): raise ValueError((w/(source+'.log')).read_text()[-900:])
        result[source]=dict(exit=r.returncode,report=output.read_text().splitlines())
        print((w/(source+'.log')).read_text(),flush=True)
    assert identity()==key
    report=dict(compiler=env['K_PIN'],inputs=key,files=result)
    saved.write_text(json.dumps(report,indent=2)+'\n')
    return report
if __name__=='__main__': mutations()
