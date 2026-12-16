"""Probe both exchange branches with synthetic events in independent roots."""
import json, tempfile, subprocess
from pathlib import Path
from hashlib import sha256
from suites import runtime,work,suite

def collect(label):
    root=Path(tempfile.mkdtemp(prefix=label+'-exchange-',dir=work))
    (work/(label+'-extra.path')).write_text(str(root))
    script=Path(__file__).with_suffix('.mjs')
    for step in ['traces','rebuild']:
        subprocess.run(['node',script,root,step],check=True)
        name=label+'-'+step
        trace=work/(name+'.calls')
        trace.write_text('')
        env=dict(runtime(),EXACT_CONTROL_DIFFERENTIAL_DIR=str(root),HOOK_CALLS=str(trace))
        result=suite(name,'--test control_differential -- --ignored --nocapture',env)
        if result['exit']:break

def results():
    def load(root,name):
        file=root/(name+'.json')
        return json.loads(file.read_text()) if file.exists() else []
    def files(root):
        paths=list(root.glob('*.json'))+[p for p in (root/'sites').rglob('*') if p.is_file()]
        return {str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in paths}
    stock,adapter=[Path((work/(label+'-extra.path')).read_text()) for label in ['stock','adapter']]
    a,b=files(stock),files(adapter)
    changed=sorted(k for k in a.keys()|b.keys() if a.get(k)!=b.get(k))
    cases=load(stock,'traces')
    frames=load(stock,'answers')
    count=len(load(stock,'rebuild'))
    tests={label+'-'+step:load(work,label+'-'+step) for label in ['stock','adapter'] for step in ['traces','rebuild']}
    calls=len((work/'adapter-rebuild.calls').read_text().splitlines()) if (work/'adapter-rebuild.calls').exists() else 0
    ok=all(t and not t['exit'] and t['passed']==1 for t in tests.values())
    return dict(tests=tests,generated_traces=len(cases),runner_frames=sum(map(len,frames)),rebuilds=count,
                refusals=len(load(stock,'publication-refusals')),files=len(a),differences=changed[:10],
                calls=calls,digest=sha256(json.dumps(a,sort_keys=True).encode()).hexdigest(),
                ok=ok and not changed and len(cases)==len(frames)>0 and count>0 and calls>0)
