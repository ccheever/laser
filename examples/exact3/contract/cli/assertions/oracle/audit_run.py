"""Compare each mutant with the vector families that call its module."""
from pathlib import Path
import resource
import subprocess
import sys
from join import join, pages, numbers, core
from replay import generate

# A mutated guard can make the native arm loop forever.
soft,hard=resource.getrlimit(resource.RLIMIT_CPU)
resource.setrlimit(resource.RLIMIT_CPU,(30,31))
directory=Path.cwd()
module=Path('subject').read_text()
prefix=""
parts=['segment.lsrk']
if module=='assert_scenarios.lsrk':
    parts+=core+['assert_scenarios.lsrk']
elif module=='vnext.lsrk':
    parts+=numbers+core+['vnext.lsrk']
elif module=='why.lsrk':
    prefix='from "text.lsrk" import base_compare\n'
    parts+=['why.lsrk']
elif module=='previews.lsrk':
    parts+=numbers+['previews.lsrk']
elif module=='route_pages.lsrk':
    parts=pages
Path('tests.lsrk').write_text(prefix+join(directory,parts)+'\n'+generate(module))
import os
sys.exit(subprocess.call([os.environ['LASER'],'test','tests.lsrk']))
