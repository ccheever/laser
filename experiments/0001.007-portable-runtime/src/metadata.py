"""Record machine, toolchain, dependency, source and payload attribution."""
from pathlib import Path
import datetime
import hashlib
import json
import os
import platform
import subprocess

root=Path(__file__).resolve().parents[1]
os.chdir(root)
commands={
    'uname':['uname','-a'], 'cpu':['lscpu'], 'memory':['free','-b'],
    'disk':['df','-B1','.'], 'rustc':['rustc','-Vv'], 'cargo':['cargo','--version'],
    'clang':['clang','--version'], 'linker':['wasm-ld','--version'],
    'python':['python3','--version'], 'dependencies':['cargo','tree','--locked'],
    'linked_libraries':['ldd','target/release/fire-portable-experiment'],
}
metadata={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
          'hostname':platform.node(),'pid':os.getpid(),'commands':{},'files':[]}
for name,command in commands.items():
    result=subprocess.run(command,text=True,capture_output=True)
    metadata['commands'][name]={'argv':command,'exit':result.returncode,
                               'stdout':result.stdout,'stderr':result.stderr}
paths=[root/'Cargo.toml',root/'Cargo.lock',root/'PLAN.md']
paths+=list((root/'src').glob('*'))
paths+=list((root/'generated').rglob('*'))
paths+=[root/'target/release/fire-portable-experiment']
for path in sorted(paths):
    if path.is_file() and not path.name.startswith('._'):
        data=path.read_bytes()
        metadata['files'].append({'path':str(path.relative_to(root)),
            'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()})
headers=list((Path.home()/'.cargo/registry/src').glob('*/rquickjs-sys-0.11.0/quickjs/quickjs.h'))
if headers:
    header=headers[0]
    metadata['quickjs_engine']={'engine':'QuickJS-NG','version_header':str(header),
        'header_sha256':hashlib.sha256(header.read_bytes()).hexdigest(),
        'version_macros':[line for line in header.read_text().splitlines()
                          if line.startswith('#define QJS_VERSION_')]}
metadata['target_build_bytes']=int(subprocess.check_output(['du','-sb','target']).decode().split()[0])
(root/'raw/metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
print('wrote raw/metadata.json')
