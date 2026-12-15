"""Link against precisely the libraries built for this reference invocation."""
import json
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1]).resolve()
tree = Path(os.environ['RUST_TREE'])
args = ['cargo','build','--offline','--locked','-p','exact-session-verify',
        '--config','profile.dev.package.exact-session-verify.opt-level=3',
        '--message-format=json-render-diagnostics']
log = subprocess.check_output(args, cwd=tree, text=True)
deps = {}
paths = set()
for line in log.splitlines():
    event = json.loads(line)
    if event['reason'] != 'compiler-artifact':
        continue
    name = event['target']['name']
    for path in map(Path,event['filenames']):
        if path.suffix in ('.rlib','.so','.dylib','.dll'):
            paths.add(str(path.parent))
        if path.suffix == '.rlib':
            deps[name] = path
def compile_rs(*args):
    subprocess.run(['rustc','--edition=2021','-O',*args], check=True)
compile_rs('--crate-type=rlib','--crate-name=vfy',out/'abi/verifier.rs','-o',out/'libvfy.rlib')
link = ['-Lnative='+str(out),'-lstatic=vfy','--extern','vfy='+str(out/'libvfy.rlib')]
for name in ('exact_session_verify','exact_core_engine','serde_json'):
    link.extend(['--extern',f'{name}={deps[name]}'])
compile_rs('oracle/reference.rs',*link,*['-Ldependency='+p for p in sorted(paths)],'-o',out/'reference')
