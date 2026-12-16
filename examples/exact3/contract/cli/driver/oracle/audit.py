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
    out=work/(module.stem+'-mutations.tsv')
    cmd='if [ -n "$DRIVER_ENV" ]; then . "$DRIVER_ENV"; fi; cat pre '+module.name+' tests > replay.lsrk && "$LASER" build replay.lsrk --release --lean --target=wasm32 -o tests.wasm && node wasm.js'
    args=['kmutate',module.name,'--root','.','--max','40','--jobs','2','--seed','1','--run',cmd,'--out',str(out)]
    legacy=args
    args=legacy[:legacy.index('--run')]+['--fast',cmd,'--run',cmd+' && "$LASER" test replay.lsrk --native-timeout-ms 3600000', '--out',str(out)]
    def checksum(parameters):
        digest = hashlib.sha256(os.environ['K_PIN'].encode())
        digest.update(json.dumps(parameters[:-1]).encode())
        for f in sorted(d.iterdir()):
            digest.update(f.name.encode())
            digest.update(f.read_bytes())
        for f in sorted((root/'vendor').rglob('*.lsrk')):
            digest.update(f.relative_to(root).as_posix().encode())
            digest.update(f.read_bytes())
        return digest.hexdigest()
    key=checksum(args)
    valid={key,checksum(legacy)}
    record=work/(module.stem+'-audit.json')
    if record.exists():
        cached=json.loads(record.read_text())
        if cached['sha256'] in valid: return dict(cached,compiler_pin=os.environ['K_PIN'])
    evidence=root/'evidence.json'
    if evidence.is_file():
        for cached in json.loads(evidence.read_text())['rungs']['2']:
            if cached.get('sha256') in valid: return dict(cached,compiler_pin=os.environ['K_PIN'])
    with (work/(module.stem+'-audit.log')).open('w') as log:
        status=subprocess.call(args,cwd=d,stdout=log,stderr=subprocess.STDOUT)
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert status in (0,1) and rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
    report=dict(compiler_pin=os.environ['K_PIN'],name='kmutate_'+module.stem,command=args[:-1]+['$WORK/'+out.name],sha256=key,
                seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
                survivors=[r for r in rows if r['result']=='SURVIVED'],exit=status)
    record.write_text(json.dumps(report,indent=2)+'\n')
    return report

def audit(vectors,only=()):
    from replay import tests
    blocks=tests(vectors)
    deps={'testing':['shared','diagnostics','text'],'profiles':['text'],'display':['text','cursor','number','fields'],'bake':['text'],'shape':['text'],'compile':['shared','diagnostics','lower','types','text','cursor','radix','fields'],'unresolved':['fields','cursor','text'],'properties':['step','cursor','text','fields','radix','number','launch'],'warnings':['types','cursor','text','fields','radix','lower']}
    with (root/'mutation-survivors.tsv').open() as ledger:
        key=lambda row: tuple(row[k] for k in ('file','line','was','became'))
        allowed={key(r) for r in csv.DictReader(ledger,delimiter='\t') if r['reason']}
    observed=set()
    for name in blocks:
        if only and name not in only: continue
        body=blocks[name]
        if name=='shape':
            import shape
            body=shape.prefix()+body
        if name=='compile':
            body='from "diagnostics.lsrk" import cli_diagnostic\n'+compile_call()+body
        if name in ('testing','properties','profiles'):
            body=(root/'sequence.lsrk').read_text()+body
        report=sweep(root/(name+'.lsrk'),body,[work/(n+'.lsrk') for n in deps.get(name,[])])
        print(name,report['refused'],report['survivors'],flush=True)
        yield report
        assert report['seeded']==40 and report['refused']+len(report['survivors'])==40
        observed.update(key(r) for r in report['survivors'])
    if only: allowed={key for key in allowed if key[0].split(".")[0] in only}
    assert observed==allowed,observed^allowed

if __name__=='__main__':
    import sys
    list(audit((root/'oracle/vectors.tsv').read_text(),sys.argv[1:]))
