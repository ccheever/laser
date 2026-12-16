"""Exercise the public plan bridge in the vendored client with its wire vectors."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import tempfile

with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    for f in [*Path('shared').glob('*.lsrk'), *Path('vendor/plan').glob('*.lsrk'),
              Path('oracle/provider_plan.lsrk')]:
        shutil.copyfile(f,work/f.name)
    def run(*args):
        subprocess.run(args,check=True,cwd=work)
    run(os.environ['LASER'],'build','provider_plan.lsrk','--target=native64','--dev','--lean',
        '--force-all-checks','--emit-abi','.','--static-lib','libclient.a','--json')
    tests = re.findall(r'^fn (test_provider_\w+)\(\) -> bool:', (work/'provider_plan.lsrk').read_text(), re.M)
    assert tests
    (work/'main.c').write_text('#include "provider_plan.h"\nint main(void) { bool ok;\n'+
        ''.join(f'if (laser_{t}(&ok) || !ok) return 1;\n' for t in tests)+'return 0; }\n')
    run('clang','-std=c11','-O0','main.c','libclient.a','-lm','-o','run')
    run('./run')
