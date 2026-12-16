"""Validate the exact input set before reusing a targeted Wasm sweep."""
import hashlib,json
from pathlib import Path
import modules,faults

def cached(c,tag,support,run):
    digest=hashlib.sha256(c.run([c.laser,'--version']).encode())
    inputs=[*modules.paths,*modules.shared,'order','oracle/cache.py','oracle/stage.py','oracle/faults.py',
            'oracle/wasm.js','oracle/vectors.jsonl',*sorted(Path('vendor/base').glob('*.lsrk')),*support]
    for path in inputs:
        digest.update(hashlib.sha256(Path(path).read_bytes()).digest())
    p=Path('oracle/mutations')/(tag+'.json')
    if p.exists():
        saved=json.loads(p.read_text())
        if saved['sha256']==digest.hexdigest():
            return saved['result']
    value=run()
    p.write_text(json.dumps(dict(sha256=digest.hexdigest(),result=value),indent=2)+'\n')
    return value

def named(c):
    result=cached(c,'named',[],lambda:faults.named(c.run,c.laser,c.stage,c.vectors))
    assert result==list(faults.edits)
    return result

def recheck(c,other,run):
    support=['oracle/modules.py','oracle/regressions.py','oracle/probes.js','oracle/regressions.js',
             'oracle/examples.jsonl',*sorted(Path('oracle/mutations').glob('*.tsv'))]
    counts,extra=cached(c,'regressions',support,run)
    return counts,extra
