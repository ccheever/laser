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
    output.with_suffix(".retained").unlink(missing_ok=True)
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
        pages=json.loads(path.read_text())
        retained=json.loads(path.with_suffix('.retained').read_text())
        assert set(retained)=={f'retained-{style}-{n}' for style in ['with','without'] for n in [8,64]}
        assert not pages.keys()&retained.keys()
        return {**pages,**retained}
    a,b=read('stock'),read('adapter')
    changed=sorted(k for k in a.keys()|b.keys() if a.get(k)!=b.get(k))
    calls=len((work/'adapter-downstream.calls').read_text().splitlines())
    result={label:json.loads((work/(label+'-downstream.json')).read_text()) for label in ('stock','adapter')}
    for label in ('stock','adapter'):
        log=(work/(label+'-downstream.log')).read_text(errors='replace')
        result[label]['panics']=[line.split('panicked at ')[1] for line in log.splitlines() if 'panicked at ' in line]
    result.update(pages=len(a),changed=changed,calls=calls,
        sha256=sha256(json.dumps(a,sort_keys=True).encode()).hexdigest())
    result['same_pages']=len(a)==20 and not changed and calls>0
    result['ok']=result['same_pages'] and all(result[k]['exit']==0 for k in ('adapter','stock'))
    return result
