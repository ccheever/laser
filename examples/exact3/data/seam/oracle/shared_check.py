"""Vendor one file into a different K caller. Use only stock Rust for the oracle."""
import report
import hashlib, json, os, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

d = Path(os.environ['TMPDIR'])
laser = os.environ['LASER']
log = []
def run(*args):
    cmd = list(map(str, args))
    log.append(shlex.join(cmd).replace(str(d), '$TMPDIR').replace(laser, '$LASER'))
    return subprocess.check_output(cmd, text=True)

def stock(name="shared"):
    messages = run('cargo','build','--offline','--locked','--release','--message-format=json',
                   '--target-dir',d/'stock-target','--manifest-path',d/'stock/Cargo.toml','-p','exact-data-seam')
    artifacts = [j for j in map(json.loads, messages.splitlines()) if j.get('reason')=='compiler-artifact']
    lib, = [j['filenames'][0] for j in artifacts if j['target']['name']=='exact_data_seam']
    dirs = sorted({str(Path(f).parent) for j in artifacts for f in j['filenames']
                   if f.endswith(('.rlib','.so','.dylib'))})
    search = [flag for directory in dirs for flag in ('-L','dependency='+directory)]
    run('rustc','--edition=2021','-O','-Clto=thin','-Ccodegen-units=1','-Cpanic=abort',*search,'--extern','exact_data_seam='+lib,
        f'oracle/{name}.rs','-o',d/f'{name}-reference')
    return run(d/f'{name}-reference')

def main(root, mode):
    vectors = Path('oracle/shared-vectors.txt').read_text()
    if not mode:
        assert stock() == vectors, 'stock DataSource answers changed'
    rows = vectors.splitlines()
    assert len(rows) == 15
    src = Path('shared/data.lsrk')
    shutil.copyfile(src, root/'data.lsrk')
    client = root/'client.lsrk'
    tests = Path('oracle/shared_client.lsrk').read_text()
    for i, row in enumerate(rows):
        tests += f'\npub fn test_call_{i}() -> bool:\n\tfacets fuel\n\treturn round_trip({row})\n'
    client.write_text(tests)
    result = report.tests(run(laser,'test',client,'--json'),client)
    assert result['ok'] and result['passed']==tests.count('pub fn test_'), result
    # Fault injection only. The preceding replay and all release builds use
    # the unchanged vendor copy. Exercise each append failure without 4 GiB.
    limited = root/'limited'
    limited.mkdir(exist_ok=True)
    (limited/'data.lsrk').write_text(src.read_text().replace('4294967295-pool.len','8-pool.len'))
    shutil.copyfile('oracle/shared_limit.lsrk',limited/'client.lsrk')
    capacity = report.tests(run(laser,'test',limited/'client.lsrk','--json'),limited/'client.lsrk')
    assert capacity['ok'] and capacity['passed']==1, capacity
    if mode == 'shared/data':
        return
    proof = {}
    for target in ('native64','wasm32'):
        v = json.loads(run(laser,'verify',client,'--lean','--target='+target,'--json'))
        assert v['ok'] and v['lean_certify_ok']
        a,t = v['lean_approved_sites'],v['lean_total_sites']
        proof[target] = dict(approved=a,residual=t-a,functions=v['total_fns'])
    run(laser,'build',client,'--release','--lean','--target=wasm32','-o',root/'client.wasm')
    wasm = int(run('node','oracle/wasm.js',root/'client.wasm'))
    assert wasm == result['passed']
    print('Shared DataSource', len(rows), 'vectors', result, 'Wasm', wasm, proof)
    if not mode:
        out = d/'evidence.json'
        evidence = json.loads(out.read_text())
        assert evidence['compiler']==os.environ['LASER_PIN']
        assert evidence['binary_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
        evidence['commands'].extend(log)
        evidence['shared'] = dict(module=str(src),sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
                                  vectors=len(rows),tests=result,wasm=wasm,lean=proof,capacity_8=capacity)
        out.write_text(json.dumps(evidence,indent=2)+'\n')

if __name__ == '__main__':
    mode = sys.argv[1] if len(sys.argv)>1 else ''
    if mode == 'shared/data':
        with tempfile.TemporaryDirectory(dir=d) as tmp:
            main(Path(tmp),mode)
    else:
        root = d/'shared'
        root.mkdir(exist_ok=True)
        main(root,mode)
