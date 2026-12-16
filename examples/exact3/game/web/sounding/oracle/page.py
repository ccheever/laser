"""Standalone example. Join intact web declarations and compare the page."""
from pathlib import Path as P
import os,sys,subprocess,json,re
out=P(os.environ['CARGO_TARGET_DIR'])/'port-sounding'
laser=os.environ['LASER']
if 'KMUTATE_ROOT' in os.environ:out=out/'mutation'
out.mkdir(parents=True,exist_ok=True)
def read(name):return P('vendor/web/'+name+'.lsrk').read_text()
src='\n'.join([P('vendor/data/text.lsrk').read_text(),P('vendor/data/digest.lsrk').read_text(),
    read('vendor/base/radix'),read('bytes'),read('session').split('@export_abi\npub fn gw_reserve')[0],
    read('schema')[read('schema').index('@export_abi\npub fn gw_export'):read('schema').index('@export_abi\npub fn gw_limit')],
    read('store/store'),P('schema.lsrk').read_text()])
def run(*args):return subprocess.check_output(args)
k=out/'page.lsrk'
k.write_text(src)
if sys.argv[1]=='build':
    run(laser,'build',k,'--lean','--release','--target=wasm32','-o',out/'page.wasm')
    sys.exit()
if sys.argv[1]=='test':
    suite=out/'page-suite.lsrk'
    suite.write_text(src+'\n'+P('oracle/page.lsrk').read_text())
    checks=json.loads(run(laser,'test',suite,'--json'))
    assert checks['ok'] and checks['passed']==2 and len(checks['entries'])==1 and checks['entries'][0]['status']=='complete'
    print(checks['passed'],checks['arms'])
    sys.exit()
# Compile the unmodified example against the reference rlibs.
libs={}
dirs=set()
for line in P(sys.argv[1]).read_text().splitlines():
    if not line.startswith('{'):continue
    row=json.loads(line)
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
        if f.endswith('.rlib'):libs[row['target']['name']]=f
args=['rustc','--edition=2021',P(os.environ['RUST_TREE'])/'game/web/sounding/examples/schema.rs','-o',out/'schema']
for dr in sorted(dirs):args+=['-L','dependency='+str(dr)]
for dep in ['exact_game_core','exact_game_drift','exact_game_web_sounding']:
    args+=['--extern',dep+'='+libs[dep]]
run(*args)
expected=run(out/'schema')
assert expected.endswith(b'\n')
(out/'reference.js').write_bytes(expected[:-1])
run(laser,'build',k,'--lean','--release','--emit-abi',out/'page-abi','--static-lib',out/'libpage.a')
stats=run(laser,'verify',k,'--lean').decode()
yes,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',stats).groups())
run(laser,'build',k,'--lean','--release','--target=wasm32','-o',out/'page.wasm')
run('node','oracle/page.cjs',out/'page.wasm',out/'reference.js')
result=run('python3','oracle/page.py','test').decode().strip()
print(json.dumps(dict(bytes=len(expected)-1,wasm='byte equality',approved=yes,residual=total-yes,replay=result)))
