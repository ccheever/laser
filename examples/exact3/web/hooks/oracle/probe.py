"""Run an upstream range fixture through the unmodified form publisher."""
from suites import runtime, work, tree, rust
from pathlib import Path
from collections import Counter
import hashlib, re, subprocess, json, tempfile

def probe():
    fixture=(rust/'web/tests/list-maximum-browser.test.mjs').read_text()
    source=fixture.split('publish(`slider-${engine}-${dev}`, `')[1].split('`, dev);')[0]
    assert '::slider-fill:' in source and source.count('press=reset')==1
    binary=Path(re.search(r'Running tests/form.rs \((.+)\)',(work/'adapter-form.log').read_text())[1])
    env=runtime()
    runner=next(v for k,v in env.items() if k.startswith('CARGO_TARGET_') and k.endswith('_RUNNER'))
    calls=work/'probe.calls'
    calls.write_text('')
    env['HOOK_CALLS']=str(calls)
    command=[runner,binary,'--exact','--ignored','route_loading_publication']
    results=[]
    for focus in (False,True):
        root=Path(tempfile.mkdtemp(dir=work,prefix='range-'))
        app=root/'app'
        app.mkdir()
        (app/'app.json').write_text(fixture.split("writeFileSync(join(app, 'app.json'), '")[1].split("'")[0])
        (app/'app.contract').write_text(source.replace('press=reset','press=reset retainFocus=true') if focus else source)
        env['EXACT_ROUTE_LOADING_BUILD']=json.dumps([str(app),str(root/'out'),False,False])
        p=subprocess.run(command,cwd=tree,env=env,text=True,stderr=subprocess.STDOUT,stdout=subprocess.PIPE)
        (work/f'probe-{focus}.log').write_text(p.stdout)
        if p.returncode: print(p.stdout[-1200:])
        html=(root/'out/index.html').read_bytes() if (root/'out/index.html').exists() else b''
        results.append(dict(retain_focus=focus,exit=p.returncode,bytes=len(html),sha256=hashlib.sha256(html).hexdigest()))
    seen=Counter(line.split('\t')[1] for line in calls.read_text().splitlines())
    result=dict(command='offline runner <form test binary> --exact --ignored route_loading_publication',
                cases=results,plan_scans=seen['web_hooks_project'],focus=seen['web_hooks_retain_focus'])
    (work/'probe.json').write_text(json.dumps(result))
    print(result)
    return result

if __name__=='__main__':probe()
