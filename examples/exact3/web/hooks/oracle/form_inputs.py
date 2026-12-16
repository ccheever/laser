"""Additional publisher inputs kept separate from the unmodified form gate."""
from hashlib import sha256
from pathlib import Path
import json, shutil
from suites import suite,work,runtime,web

def collect(label):
    name=label+'-downstream'
    output=work/(name+'-pages.json')
    trace=work/(name+'.calls')
    trace.write_text('')
    output.unlink(missing_ok=True)
    target=web/'tests/hooks_form_inputs.rs'
    source=Path(__file__).with_suffix('.rs')
    assert not target.exists() or target.read_bytes()==source.read_bytes()
    try:
        shutil.copyfile(source,target)
        env=dict(runtime(),HOOK_FORM_PAGES=str(output),HOOK_CALLS=str(trace))
        return suite(name,'--test hooks_form_inputs -- downstream_form_',env)
    finally:
        target.unlink(missing_ok=True)

def results():
    def read(label):
        path=work/(label+'-downstream-pages.json')
        return json.loads(path.read_text()) if path.exists() else {}
    a,b=read('stock'),read('adapter')
    changed=sorted(k for k in a.keys()|b.keys() if a.get(k)!=b.get(k))
    calls=len((work/'adapter-downstream.calls').read_text().splitlines())
    result={label:json.loads((work/(label+'-downstream.json')).read_text()) for label in ('stock','adapter')}
    for label in ('stock','adapter'):
        log=(work/(label+'-downstream.log')).read_text(errors='replace')
        result[label]['panics']=[line.split('panicked at ')[1] for line in log.splitlines() if 'panicked at ' in line]
    result.update(pages=len(a),changed=changed,calls=calls,
        sha256=sha256(json.dumps(a,sort_keys=True).encode()).hexdigest())
    result['ok']=len(a)==16 and not changed and calls>0 and all(result[k]['exit']==0 for k in ('adapter','stock'))
    return result
