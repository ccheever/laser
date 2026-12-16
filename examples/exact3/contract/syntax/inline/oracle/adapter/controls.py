"""Trace actual successful ABI calls. Exercise each installed entry in isolation."""
from pathlib import Path
import json, os, re, subprocess, sys
here=Path(os.environ['here'])
adapter=Path(__file__).parent
src=here/'work/contract/syntax/src'
direct={'cs_lifted':200,'cs_hoisted':201,'cs_in_publish':202,'cs_in_read':203}

if sys.argv[1]=='instrument':
    # The extra branch lives below the adapter. It cannot short-circuit
    # the comparison or signal a failure on the adapter's behalf.
    s=Path('bridge/bridge.rs').read_text()
    trace=(adapter/'invoke.rs').read_text().split('pub(crate) fn trace',1)[1].split('\nimpl Doc',1)[0]
    for name,code in dict(direct,cs_in_apply='op').items():
        i=s.index('{',s.index('pub fn '+name+'('))+1
        j=s.index('    Ok(out_ret)',i)
        s=s[:i]+f'''
    if std::env::var("CS_INLINE_SKIP").ok().and_then(|s|s.parse::<u32>().ok())==Some({code}) {{
        return Ok(std::env::var("CS_INLINE_STUB").unwrap().parse().unwrap());
    }}
'''+s[i:j]+f'    if out_ret!=u32::MAX {{crate::trace({code});}}\n'+s[j:]
    Path('instrumented.rs').write_text(s+'\npub(crate) fn trace'+trace)
    sys.exit()

paths=[src/'inline.rs']+[src/'inline'/f'{f}.rs' for f in ['owned','routes','vnext','use_node']]
source='\n'.join(p.read_text() for p in paths+[src/'inline_loan.rs'])
assert set(re.findall(r'inline_ffi::(\w+)\(',source))==set(direct)|{'cs_in_apply'}
ops={int(op) for op in re.findall(r'\.run\((\d+),',source)}|set(direct.values())
binary,=[r['executable'] for line in open(here/'test-artifacts') for r in [json.loads(line)]
    if r.get('executable') and r['target']['name']=='contract_syntax' and r['profile']['test']]
probe='inline::loan_checks::compare_entries'
def run(test,**kw):
    cmd=[binary,'--exact',test]+(['--ignored'] if test==probe else [])
    return subprocess.run(cmd,env={**os.environ,**kw},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=20)
calls=here/'probe-calls'
calls.write_text('')
baseline=run(probe,CS_INLINE_CALLS=str(calls))
(here/'probe.log').write_bytes(baseline.stdout)
assert baseline.returncode==0 and b'1 passed' in baseline.stdout,'see probe.log'
hits={op:[] for op in ops}
for line in (calls.read_text()+(here/'invocations').read_text()).splitlines():
    name,op=line.rsplit(' ',1)
    if int(op) in hits and (name==probe or name.startswith('inline::tests::')):
        hits[int(op)].append(name)
assert all(hits.values()),[op for op,v in hits.items() if not v]
rejected={}
for op,tests in sorted(hits.items()):
    for test in sorted(set(tests),key=lambda t:(t!=probe,t)):
        for value in ([0,1] if op in (1,2,4,5,7,8,10,12,18,34,39) else [0]):
            bad=run(test,CS_INLINE_SKIP=str(op),CS_INLINE_STUB=str(value))
            if bad.returncode==101 and f'test {test} ... FAILED'.encode() in bad.stdout:
                rejected[op]=[test,value]
                (here/f'control-{op}.log').write_bytes(bad.stdout)
                break
        if op in rejected:break
    if op not in rejected:print('accepted bypass',op,flush=True)
result=dict(entries=len(ops),refused=len(rejected),cases=rejected)
(here/'controls.json').write_text(json.dumps(result,indent=2)+'\n')
assert ops==set(rejected),sorted(ops-set(rejected))
print('Refused all',len(ops),'entry bypasses')
