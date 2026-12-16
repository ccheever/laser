"""Compare each mutant with the vector families that call its module."""
from pathlib import Path
import resource
import subprocess
import sys
from join import join, pages, numbers, core, lower
from replay import generate

# A mutated guard can make the native arm loop forever.
resource.setrlimit(resource.RLIMIT_CPU,(30,31))
module=Path('subject').read_text() if len(sys.argv)==1 else sys.argv[1]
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
result=subprocess.call([laser,'test','tests.lsrk'])
if result==0 and module=='payloads.lsrk':
    names=['put','get','snapshot','init']
    exports=[s for name in names for s in ('--wasm-export','laser_cli_payload_'+name)]
    subprocess.run([laser,'build','tests.lsrk','--target=wasm32','--release','--lean',*exports,'-o','payloads.wasm'],check=True)
    result=subprocess.call(['node','wasm.js','payloads'])
sys.exit(result)
