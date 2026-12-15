"""Run both Rust trees offline. Backend failures are data and fail the gate."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json, re, subprocess, os
from suites import work,src,rust,tree,checkout,assigned,runtime,suite
from adapter.install import install
import capture, full

def adapter():
    checkout()
    install(work,src,rust)
    env=runtime()
    calls=work/'adapter.calls'
    calls.write_text('')
    env['HOOK_CALLS']=str(calls)
    data=assigned('adapter',env)
    (work/'adapter.json').write_text(json.dumps(data,indent=2))
    full.check('adapter-full')

def files(label):
    root=Path((work/(label+'.path')).read_text())
    paths=sorted(p for p in (root/'sites').rglob('*') if p.is_file())
    paths+=sorted(p for p in (root/'out').rglob('*') if p.is_file())
    paths.extend([root/'publication-refusals.json',root/'fixtures.json'])
    return {str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in paths}

def trace(path):
    rows=[x.split('\t') for x in path.read_text().splitlines()]
    return dict(calls=dict(Counter(b for a,b in rows)),test_threads=len({a for a,b in rows if a!='-'}))

def results():
    def load(label):
        return json.loads((work/(label+'.json')).read_text())
    def output(label):
        text=(work/(label+'.log')).read_text(errors='replace')
        problems=re.findall(r"thread '([^']+)' .*? panicked at (.*?):\n([^\n]*)",text)
        return [re.sub(r'/Users/[^ ]*|/home/[^ ]*','[scratch]',f'{test} {at} {message}')[:300]
                for test,at,message in problems]
    a,b=files('stock'),files('adapter')
    changed=sorted(k for k in a.keys()|b.keys() if a.get(k)!=b.get(k))
    out=dict(stock=load('stock'),adapter=load('adapter'),dependent=load('adapter-full-dependent'),
        dependent_stock=load('stock-full-dependent'),web=load('adapter-full-web'),
        assigned_trace=trace(work/'adapter.calls'),full_trace=trace(work/'adapter-full.calls'),
        outputs=dict(stock=len(a),adapter=len(b),differences=len(changed),examples=changed[:10],
                     digest=sha256(json.dumps(a,sort_keys=True).encode()).hexdigest()))
    out['diagnostics']={name:output(name) for name in ['stock-form','adapter-form','adapter-full-web',
                                                         'stock-full-dependent','adapter-full-dependent']}
    out['same_dependent_failures']=out['dependent'].get('failures')==out['dependent_stock'].get('failures')
    out['same_form_failures']=out['diagnostics']['stock-form']==out['diagnostics']['adapter-form']
    from adapter.trace import check,skip_mutations
    calls=set(out['assigned_trace']['calls'])|set(out['full_trace']['calls'])
    missing=check(calls)
    out['unseen']=missing
    out['trace_omissions_detected']=skip_mutations(calls)
    out['ok']=not changed and not missing and not out['web']['exit'] and not out['dependent']['exit'] and all(
        out['adapter'].get(n,{}).get('exit')==0 for n in ['hooks','form','submit','exchange'])
    return out

def before():
    checkout()
    env=runtime()
    data=assigned('stock',env)
    (work/'stock.json').write_text(json.dumps(data,indent=2))
    suite('stock-full-dependent','',env,'exact-web-routes-check')
    capture.capture()

if __name__=='__main__':
    adapter()
    print(results()['outputs'])
