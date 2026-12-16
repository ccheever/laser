"""Standalone example, build script, final replays and bypass controls."""
import json
import re
import shutil
from pathlib import Path
from common import root, rust, work, run, commands, laser, libraries, env
from extra import example, directives
from bypass import bypass
from replay import program

def extra_build(label, pair):
    body,test=pair
    (work/(label+'.lsrk')).write_text(body)
    (work/(label+'_test.lsrk')).write_text(body+test)
    data=run(laser,'build',label+'.lsrk','--release','--lean','--static-lib',
             f'lib{label}.a','--emit-abi','abi')
    good,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',data).groups())
    run(laser,'build',label+'.lsrk','--release','--lean','--target=wasm32','-o',label+'.wasm')
    return dict(approved=good,residual=total-good,wasm_bytes=(work/(label+'.wasm')).stat().st_size)

for f in Path('named.order').read_text().split():
    if f.startswith('vendor/'):
        assert Path(f).read_bytes()==(Path('..')/f[7:]).read_bytes()
named=extra_build('named',example())
build=extra_build('directives',directives())
run('rustc','--edition=2021',rust/'store/web-host/build.rs','-o','directives')
for target in ['wasm32-unknown-unknown','aarch64-apple-darwin','wasm32-unknown-unknowx']:
    actual=run('env','TARGET='+target,'./directives')
    want='cargo::rustc-link-arg-cdylib=--strip-debug\ncargo::rustc-link-arg-cdylib=--compress-relocations\n'
    assert actual==(want if target=='wasm32-unknown-unknown' else '')
shutil.copy(root/'oracle/example.rs',work)
run('rustc','--edition=2021','-O','example.rs','-L.','-lstatic=named','-o','example')
expected=(root/'oracle/named.json').read_text()
result=run('cargo','run','--offline','--locked','--release','-p','exact-store-web-host','--example','named',cwd=rust)
assert result.splitlines()[-1]+'\n'==expected==run('./example')
body,test=program()
assert body==(work/'host.lsrk').read_text()
(work/'final_test.lsrk').write_text(body+test)
paths=['final_test.lsrk','named_test.lsrk','directives_test.lsrk']
replay=json.loads(run(laser,'test',*paths,'--json','--pilot-fuel','200000000'))
assert replay['ok'] and replay['passed']>0 and not replay['failed']
assert [(e['path'],e['status']) for e in replay['entries']]==[(f,'complete') for f in paths]
assert set(replay['arms'])=={'pilot','native-o3','native-asan-ubsan'}
native=libraries()
env['CARGO_PROFILE_RELEASE_PANIC']='abort'
opts=libraries('wasm32-unknown-unknown')+['-Cpanic=abort','--crate-type=cdylib',
    '-Clink-arg=--strip-debug','-Clink-arg=--compress-relocations']
controls=bypass(work,root,run,opts,native)
worker=json.loads(run('node',root/'oracle/worker.mjs'))
report=dict(named=named,build=build,examples=len(json.loads(expected)),replay=replay['passed'],
            arms=replay['arms'],bypass_refused=controls,worker=worker,commands=commands)
print({k:v for k,v in report.items() if k!='commands'})
(work/'supplement.json').write_text(json.dumps(report,indent=2)+'\n')
