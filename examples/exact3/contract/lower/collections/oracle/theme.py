"""Compare the complete private token resolver, including its recursive callbacks."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

oracle = Path(__file__).resolve().parent

def style_bypasses(work, harness, cmd, env):
    probe = harness.split('fn next(')[0]+(oracle/'style_probe.rs').read_text()
    (work/'style_probe.rs').write_text(probe)
    names = {'theme.rs':'style_probe.rs','theme':'style_probe'}
    compile_probe = [names.get(a,a) for a in cmd]
    subprocess.run(compile_probe,cwd=work,env=env,check=True)
    subprocess.run(['./style_probe'], cwd=work, env=env, check=True)
    refused=[]
    for service in ('column','scale','token','group','fold','style'):
        name='cl_col_'+service
        trace=work/(name+'.style')
        trace.unlink(missing_ok=True)
        result = subprocess.run(['./style_probe'], cwd=work, env=dict(
            env, CL_ABI_SKIP=name, CL_ABI_TRACE=str(trace)), text=True,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (work/(name+'.style.log')).write_text(result.stdout)
        assert f'\t{name}\t1\n' in trace.read_text()
        assert result.returncode and 'panicked at' in result.stdout, name
        refused.append(name)
    return refused


def compare(work, tree, bypass=False):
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
    original = source[source.index('fn point_margin('):source.index('/// Refuse publication')]
    window = source[source.index('#[derive(Clone, Copy, PartialEq)]'):source.index('/// Normalize a')]
    bridge = (oracle/'adapter/theme.rs').read_text()
    harness = (oracle/'theme.rs').read_text()
    for slot, code in [('WINDOW', window), ('ORIGINAL', original), ('BRIDGE', bridge)]:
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
    for key in ['theme','alias','normalize','scale','style','margin']:
        data[key] = int(data[key])
        assert data[key] >= 1_000_000
    data['source_sha256'] = hashlib.sha256((work/'joined.lsrk').read_bytes()).hexdigest()
    data['native_sha256'] = hashlib.sha256((work/'collections.lsrk').read_bytes()).hexdigest()
    data['harness_sha256'] = hashlib.sha256(harness.encode()).hexdigest()
    data['compiler'] = os.environ['K_PIN']
    data['command'] = 'python3 -B oracle/theme.py "$BUILD"'
    if bypass:
        data['bypasses'] = style_bypasses(work,harness,cmd,env)
        data['command'] += ' --bypass'
        print('style resolver bypasses rejected',len(data['bypasses']),flush=True)
    (work/'theme-evidence.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__ == '__main__':
    compare(Path(sys.argv[1]), Path(os.environ['RUST_TREE']), '--bypass' in sys.argv)
