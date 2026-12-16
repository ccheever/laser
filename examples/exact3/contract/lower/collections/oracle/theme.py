"""Compare the complete private token resolver, including its recursive callbacks."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

oracle = Path(__file__).resolve().parent

def compare(work, tree):
    work = work.resolve()
    deps = {}
    paths = set()
    for line in (work/'cargo.log').read_text().splitlines():
        if not line.startswith('{'):
            continue
        row = json.loads(line)
        for f in row.get('filenames', []):
            paths.add(Path(f).parent)
            if f.endswith('.rlib'):
                deps[row['target']['name']] = f
    source = (tree/'contract/lower/src/collection.rs').read_text()
    original = source[source.index('fn measure_length_in('):source.index('/// A fixed nonnegative margin')]
    bridge = (oracle/'adapter/theme.rs').read_text()
    bridge = bridge[bridge.index('fn measure_length_in('):]
    harness = (oracle/'theme.rs').read_text()
    for slot, code in [('ORIGINAL', original), ('BRIDGE', bridge)]:
        harness = harness.replace('// '+slot, code)
    (work/'theme.rs').write_text(harness)
    cmd = ['rustc','--edition=2021','-O','theme.rs','-o','theme','--extern','cl_ffi=libcl_ffi.rlib']
    for path in sorted(paths):
        cmd.extend(['-L',f'dependency={path}'])
    for name in ['exact_kernel_style','exact_num']:
        cmd.extend(['--extern',f'{name}={deps[name]}'])
    env = dict(os.environ, TMPDIR=str(work))
    subprocess.run(cmd,cwd=work,env=env,check=True)
    stats = subprocess.check_output(['./theme'],cwd=work,env=env,text=True)
    print(stats,flush=True)
    data = dict(item.split('=') for item in stats.split())
    for key in ['theme','alias','normalize','scale','style']:
        data[key] = int(data[key])
        assert data[key] >= 1_000_000
    data['source_sha256'] = hashlib.sha256((work/'joined.lsrk').read_bytes()).hexdigest()
    data['native_sha256'] = hashlib.sha256((work/'collections.lsrk').read_bytes()).hexdigest()
    data['harness_sha256'] = hashlib.sha256(harness.encode()).hexdigest()
    data['compiler'] = os.environ['K_PIN']
    data['command'] = 'python3 -B oracle/theme.py "$BUILD"'
    (work/'theme-evidence.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__ == '__main__':
    compare(Path(sys.argv[1]), Path(os.environ['RUST_TREE']))
