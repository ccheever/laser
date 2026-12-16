"""Compare each mutant with the vector families that call its module."""
from pathlib import Path
import re, json
import subprocess
import sys
from join import join, pages, numbers, core, lower
from replay import generate

# A mutated guard can make the native arm loop forever.
module=next((x for x in sys.argv[1:] if x.endswith('.lsrk')),None) or Path('subject').read_text()
prefix=""
parts=['segment.lsrk']
if module in ('seams.lsrk','provenance_pass.lsrk'):
    parts=[module]
elif module=='payloads.lsrk':
    parts+=core+['assert_scenarios.lsrk',module]
elif module=='assert_scenarios.lsrk':
    parts+=core+['assert_scenarios.lsrk']
elif module=='turns.lsrk':
    parts=pages+numbers+core+['vnext.lsrk','assert_scenarios.lsrk','page_errors.lsrk','page_pass.lsrk','turns.lsrk']
elif module=='assert_flow.lsrk':
    parts+=numbers+core+['vnext.lsrk','assert_flow.lsrk']
elif module=='vnext.lsrk':
    parts+=numbers+core+['vnext.lsrk']
elif module=='snapshots.lsrk':
    parts+=numbers+core+['vnext.lsrk','snapshots.lsrk']
elif module=='page_pass.lsrk':
    parts=pages+numbers+core+['page_errors.lsrk','page_pass.lsrk']
elif module=='page_errors.lsrk':
    parts+=numbers+core+['page_errors.lsrk']
elif module==lower[1]:
    prefix='from "text.lsrk" import base_compare\n'
    parts+=lower
elif module in ('matches.lsrk','links.lsrk'):
    prefix='from "text.lsrk" import base_compare\n'
    parts+=[module]
elif module=='why.lsrk':
    prefix='from "text.lsrk" import base_compare\n'
    parts+=['why.lsrk']
elif module=='previews.lsrk':
    parts+=numbers+['previews.lsrk']
elif module=='leases.lsrk':
    parts=pages+core+[module]
elif module=='route_pages.lsrk':
    parts=pages
Path('tests.lsrk').write_text(prefix+join(Path.cwd(),parts)+'\n'+generate(module))
import os
if '--render' in sys.argv: sys.exit(0)
laser=os.environ['LASER']
if '--fast' in sys.argv:
    tests=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',Path('tests.lsrk').read_text(),re.M)
    assert tests
    flags=[arg for name in tests for arg in ('--wasm-export','laser_'+name)]
    Path('fast.wasm').unlink(missing_ok=True)
    subprocess.run([laser,'build','tests.lsrk','--target=wasm32','--dev','--force-all-checks',
                    *flags,'-o','fast.wasm'],check=True,stdout=subprocess.DEVNULL)
    try:
        # A nonterminating mutant falls back to the full runner.
        result=subprocess.call(['node','fast.js','fast.wasm',*tests],timeout=12,stdout=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        result=0
    sys.exit(result)
arm=subprocess.run([laser,'test','tests.lsrk','--json','--native-timeout-ms','30000'],
                   stdout=subprocess.PIPE,text=True)
result=arm.returncode
data=json.loads(arm.stdout)
if result or not data['ok']:
    print(arm.stdout)
    result=1
else:
    assert len(data['entries'])==1 and data['entries'][0]['status']=='complete' and data['passed']>0

if result==0 and module=='payloads.lsrk':
    names=['put','get','snapshot','init']
    exports=[s for name in names for s in ('--wasm-export','laser_cli_payload_'+name)]
    subprocess.run([laser,'build','tests.lsrk','--target=wasm32','--release','--lean',*exports,'-o','payloads.wasm'],check=True)
    result=subprocess.call(['node','wasm.js','payloads'])
sys.exit(result)
