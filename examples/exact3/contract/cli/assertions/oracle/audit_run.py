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
if module=='assert_scenarios.lsrk':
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
elif module=='matches.lsrk':
    prefix='from "text.lsrk" import base_compare\n'
    parts+=['matches.lsrk']
elif module=='why.lsrk':
    prefix='from "text.lsrk" import base_compare\n'
    parts+=['why.lsrk']
elif module=='previews.lsrk':
    parts+=numbers+['previews.lsrk']
elif module=='route_pages.lsrk':
    parts=pages
Path('tests.lsrk').write_text(prefix+join(Path.cwd(),parts)+'\n'+generate(module))
import os
sys.exit(subprocess.call([os.environ['LASER'],'test','tests.lsrk']))
