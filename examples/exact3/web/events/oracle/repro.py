from peers import tested
"""Run the provider examples and turn measured integration traces into replay counts."""
import json,re,os,hashlib
from pathlib import Path as P
from census import join_sources

def examples(work,body,run):
    log=(work/'assigned.log').read_text()
    calls={line.split('\t')[0] for path in (work/'calls-assigned').iterdir() for line in path.read_text().splitlines()}
    matches=re.findall(r'Running (?:tests/)?(\w+)\.rs .*?\n(.*?)test result:',log,re.S)
    trace={}
    extra=''
    for name,block in matches:
        cases=re.findall(r'^test (\S+) \.\.\. ',block,re.M)
        assert cases and len(cases)==len(set(cases))
        bits=bytes(int(c in calls) for c in cases)
        missed=sorted(set(cases)-calls)
        trace[name]=dict(cases=len(bits),missing=missed)
        encoded=''.join('\\x%02x'%n for n in bits)
        extra+=f'\npub fn test_web_events_{name}_trace() -> bool:\n\tfacets fuel\n\treturn web_events_absent(b"{encoded}")=={len(missed)}\n'
    assert set(trace)=={'draft','events','dialog_commands','dynamic_controls'}
    parts=[P('../regions')/(f+'.lsrk') for f in ('eligibility','name_guards','graph')]
    provider='\n'.join(p.read_text() for p in parts)
    # name_guards also uses this private helper. Keep its exact body
    # without pulling in unrelated routing and chunk publication imports.
    readers=P('../regions/bytes.lsrk').read_text()
    provider+='\n'+re.search(r'(?m)^fn web_regions_at\(.*(?:\n\t[^\n]*)+',readers)[0]
    windows='\n'.join((P('../windows')/f).read_text() for f in ('bytes.lsrk','reach.lsrk','reach_runtime.lsrk'))
    code=join_sources(windows,body,provider)+'\n'+'\n'.join(p.read_text() for p in sorted(P('repro').glob('*.lsrk')))+extra
    src=work/'provider_examples.lsrk'
    src.write_text(code)
    laser=os.environ['LASER']
    tests=tested(json.loads(run(laser,'test',src,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000')),src)
    assert tests['ok'] and tests['passed']==code.count('pub fn test_web_')
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',work/'provider_examples.wasm')
    n=int(run('node','oracle/wasm.mjs',work/'provider_examples.wasm'))
    assert n==tests['passed']
    return dict(trace=trace,arms=tests,wasm=n,windows_sha256=hashlib.sha256(windows.encode()).hexdigest(),
                regions_sha256=hashlib.sha256(provider.encode()).hexdigest())
