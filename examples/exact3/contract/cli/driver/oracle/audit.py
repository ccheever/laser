import csv
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path
from stage import root, work, compile_call

def sweep(module, replay, dependencies):
    d = work/('audit_'+module.stem)
    if d.exists(): shutil.rmtree(d)
    d.mkdir()
    for f in dependencies:
        shutil.copy(f,d)
    shutil.copy(module,d)
    imports=[line for line in replay.splitlines() if line.startswith('from ')]
    (d/'pre').write_text(''.join(line+'\n' for line in imports))
    replay='\n'.join(l for l in replay.splitlines() if l not in imports)+'\n'
    (d/'tests').write_text(replay.replace('pub fn test_cli_', '@export_abi\npub fn test_cli_'))
    shutil.copy(root/'oracle/wasm.js',d)
    digest = hashlib.sha256(os.environ['K_PIN'].encode())
    for f in sorted(d.iterdir()):
        digest.update(f.name.encode())
        digest.update(f.read_bytes())
    key=digest.hexdigest()
    record=work/(module.stem+'-audit.json')
    if record.exists():
        cached=json.loads(record.read_text())
        if cached['sha256']==key: return cached
    out=work/(module.stem+'-mutations.tsv')
    cmd='if [ -n "$DRIVER_ENV" ]; then . "$DRIVER_ENV"; fi; cat pre '+module.name+' tests > replay.lsrk && "$LASER" build replay.lsrk --release --lean --target=wasm32 -o tests.wasm && node wasm.js'
    args=['kmutate',module.name,'--root','.','--seed','1','--run',cmd,'--out',str(out)]
    with (work/(module.stem+'-audit.log')).open('w') as log:
        status=subprocess.call(args,cwd=d,stdout=log,stderr=subprocess.STDOUT)
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert status in (0,1) and rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
    report=dict(name='kmutate_'+module.stem,command=args[:-1]+['$WORK/'+out.name],sha256=key,
                seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
                survivors=[r for r in rows if r['result']=='SURVIVED'],exit=status)
    record.write_text(json.dumps(report,indent=2)+'\n')
    return report

def audit(vectors):
    from replay import tests
    blocks=tests(vectors)
    deps={'bake':['text'],'shape':['text'],'compile':['shared','diagnostics'],'unresolved':['fields','cursor','text'],'properties':['cursor','text','fields','radix','number','launch'],'warnings':['types','cursor','text','fields','radix','lower']}
    for name in blocks:
        body=blocks[name]
        if name=='shape':
            import shape
            body=shape.prefix()+body
        if name=='compile':
            body='from "diagnostics.lsrk" import cli_diagnostic\n'+compile_call()+body
        if name in ('testing','properties'):
            body=(root/'sequence.lsrk').read_text()+body
        report=sweep(root/(name+'.lsrk'),body,[work/(n+'.lsrk') for n in deps.get(name,[])])
        print(name,report['refused'],report['survivors'],flush=True)
        yield report

if __name__=='__main__':
    list(audit((root/'oracle/vectors.tsv').read_text()))
