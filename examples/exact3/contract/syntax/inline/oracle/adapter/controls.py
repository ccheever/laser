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
        s=s.replace('pub fn '+name+'(', '#[track_caller]\npub fn '+name+'(')
        i=s.index('{',s.index('pub fn '+name+'('))+1
        j=s.index('    Ok(out_ret)',i)
        s=s[:i]+f'''
    if std::env::var("CS_INLINE_SKIP").ok().and_then(|s|s.parse::<u32>().ok())==Some({code}) {{
        let pos=std::panic::Location::caller();
        let site=format!("{{}}:{{}}",std::path::Path::new(pos.file()).file_name().unwrap().to_string_lossy(),pos.line());
        if std::env::var("CS_INLINE_SITES").unwrap().split(',').any(|s|s.is_empty()||s==site){{
            return Ok(std::env::var("CS_INLINE_STUB").unwrap().parse().unwrap());
        }}
    }}
'''+s[i:j]+f'    if out_ret!=u32::MAX {{crate::trace({code});}}\n'+s[j:]
    Path('instrumented.rs').write_text(s+'\npub(crate) fn trace'+trace)
    sys.exit()

paths=[src/'inline.rs']+[src/'inline'/f'{f}.rs' for f in ['owned','routes','vnext','use_node']]
source='\n'.join(p.read_text() for p in paths+[src/'inline_loan.rs'])
assert set(re.findall(r'inline_ffi::(\w+)\(',source))==set(direct)|{'cs_in_apply'}
# Several functions share one operation. Challenge each caller independently.
entries={name:(op,[]) for name,op in direct.items()}
for path in paths+[src/'inline_loan.rs']:
    contents=path.read_text()
    for m in re.finditer(r'\.run\(\s*(\d+)\s*,',contents):
        op=int(m[1])
        fn=re.findall(r'\bfn (\w+)',contents[:m.start()])[-1]
        key=f'{op}-{path.stem}-{fn}'
        line=contents.count('\n',0,m.start())+1
        entries.setdefault(key,(op,[]))[1].append(f'{path.name}:{line}')
inventory='\n'.join(sorted(entries))+'\n'
(here/'entries.txt').write_text(inventory)
if sys.argv[1]=='inventory':sys.exit()
assert inventory==(adapter/'entries.txt').read_text(),'installed adapter entries changed'
ops={op for op,_ in entries.values()}
binary,=[r['executable'] for line in open(here/'test-artifacts') for r in [json.loads(line)]
    if r.get('executable') and r['target']['name']=='contract_syntax' and r['profile']['test']]
probe='inline::loan_checks::compare_entries'
def run(test,**kw):
    cmd=[binary,'--exact',test]+(['--ignored'] if test==probe else [])
    return subprocess.run(cmd,env={**os.environ,**kw},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=20)
sites=subprocess.run([binary,'--exact','inline::loan_checks::compare_sites','--ignored'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
(here/'sites.log').write_bytes(sites.stdout)
assert sites.returncode==0 and b'1 passed' in sites.stdout,'see sites.log'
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
for key,(op,sites) in sorted(entries.items()):
    tests=hits[op]
    for test in sorted(set(tests),key=lambda t:(t!=probe,t)):
        for value in ([0,1] if op in (1,2,4,5,7,8,10,12,18,34,39) else [0]):
            bad=run(test,CS_INLINE_SITES=",".join(sites),CS_INLINE_SKIP=str(op),CS_INLINE_STUB=str(value))
            if bad.returncode==101 and f'test {test} ... FAILED'.encode() in bad.stdout:
                rejected[key]=[test,value]
                (here/f'control-{key}.log').write_bytes(bad.stdout)
                break
        if key in rejected:break
    if key not in rejected:print('accepted bypass',key,flush=True)
result=dict(operations=len(ops),entries=len(entries),refused=len(rejected),cases=rejected)
(here/'controls.json').write_text(json.dumps(result,indent=2)+'\n')
assert set(entries)==set(rejected),sorted(set(entries)-set(rejected))
print('Refused all',len(entries),'entry bypasses')
