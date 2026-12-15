import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

env = os.environ
work = Path(env['TMPDIR']).resolve()
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
if mode not in {'check','k','vectors','capture','harvest','bench','audit','native','assigned'}:
    sys.exit('usage: ./check.sh [k|vectors|capture|harvest|bench|audit|native|assigned]')
evidence = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
stage = evidence['rung1'] = dict(commands=[])


def clean(s):
    s = s.replace(str(Path.cwd()), '$GROUP')
    for k in ['LASER', 'RUST_TREE', 'TMPDIR', 'CARGO_TARGET_DIR', 'HOME']:
        if env.get(k):
            for value in (env[k], str(Path(env[k]).resolve())):
                s = s.replace(value, '$'+k)
    return s


def run(*cmd, reject=False, assertion=False, **kwargs):
    label = clean(shlex.join(list(map(str, cmd))))
    if 'SKIP_ENTRY' in kwargs.get('env',{}):
        label = 'SKIP_ENTRY='+shlex.quote(kwargs['env']['SKIP_ENTRY'])+' '+label
    stage['commands'].append(label)
    print(label[:150], flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-2000:]+p.stderr[-3000:])
    if assertion:
        assert 'assertion `left == right` failed' in p.stderr,p.stderr
    return p.stdout


def libs():
    rust = Path(env['RUST_TREE'])
    version = run('rustc','--version').strip()
    assert version.split()[1] == re.search('channel = "(.*?)"', (rust/'rust-toolchain.toml').read_text())[1]
    evidence['rustc'] = version
    output = run('cargo','build','--offline','--locked','--manifest-path',rust/'Cargo.toml',
                 '-p','exact-static-web','--message-format=json')
    dirs, packages = set(), {}
    for line in output.splitlines():
        row = json.loads(line)
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                dirs.add(str(Path(f).parent))
                packages[row['target']['name']] = f
    args = [a for d in sorted(dirs) for a in ('-L',d)]
    for name in ['exact_static_web','contract_types']:
        args += ['--extern',name+'='+packages[name]]
    (work/'libs').write_text('\n'.join(args)+'\n')
    return ['-O','--edition=2021','@'+str(work/'libs')]


def harvest():
    rust = Path(env['RUST_TREE'])/'web/src'
    module = (rust/'sanitize.rs').read_text()
    events = (rust/'events.rs').read_text()
    # These are crate-private. Compile the two bodies verbatim next to the
    # linked public oracle and let Rust evaluate the private list as well.
    pieces = {
        'WRAP_RS': re.search(r'(?ms)^pub\(crate\) fn wrap_fragment_href\(.*?^}',module)[0],
        'REPLACE_RS': re.search(r'(?ms)^pub\(crate\) fn replace_once\(.*?^}',events)[0],
        'MATH_ATTRS': re.search(r'(?ms)^const MATHML_CORE_ATTRS.*?= (&\[.*?^\]);',module)[1],
    }
    settings = dict(env)
    for k,data in pieces.items():
        (work/k).write_text(data+'\n')
        settings[k] = str(work/k)
    args = libs()
    run('rustc','oracle/harvest.rs',*args,'-o',work/'harvest',env=settings)
    vectors = run(work/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest':
        path.write_text(vectors)
    assert vectors==path.read_text()
    return args


def replay(src):
    from vectors import tests, packed
    rows = Path('oracle/vectors.tsv').read_text().splitlines()
    (work/'rows.bin').write_bytes(b''.join(map(packed,rows)))
    source = ('from "url.lsrk" import ct_admit_url_scheme, ct_allowed_schemes, ct_runtime_safe_href_js\n'
              +src.read_text()+'\n'+Path('oracle/replay.lsrk').read_text())
    path = work/'replay.lsrk'
    path.write_text(source+'\n'+'\n'.join(tests(rows)))
    result = json.loads(run(laser,'test',path,'--pilot-fuel','200000000','--json'))
    print(result,flush=True)
    assert result['ok'] and result['passed']==path.read_text().count('pub fn test_web_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'], arms=result['arms'],vectors=len(rows),
                 observed_inputs=len(Path('oracle/inputs.tsv').read_text().splitlines()),
                 pilot_fuel=result['pilot_fuel'], fuel_exhausted=result['fuel_exhausted'])
    path.write_text(source)
    run(laser,'build',path,'--release','--lean','--target=wasm32','-o',work/'rows.wasm')
    stage['wasm'] = json.loads(run('node','oracle/wasm.mjs',work/'rows.wasm',work/'rows.bin'))


def benchmark():
    module = (Path(env['RUST_TREE'])/'web/src/sanitize.rs').read_text()
    script = re.search(r'(?ms)^pub fn escape_inline_script\(.*?^}',module)[0]
    (work/'script.rs').write_text(script+'\n')
    run('rustc','--edition=2021','-O','oracle/bench.rs','-L',work,'-lstatic=sanitize',
        '-o',work/'bench',env=dict(env,SCRIPT_RS=str(work/'script.rs'),BINDINGS=str(work/'sanitize.rs')))
    data = run(work/'bench')
    print(data)
    Path('baseline.txt').write_text(data)


def main():
    global stage
    if mode=='capture':
        from capture import capture
        sys.exit(capture())
    snapshot = run('python3','../../base/refresh.py','vendor/base')
    print(clean(snapshot.strip()),flush=True)
    stage['base'] = clean(snapshot.strip()).splitlines()
    for path in ['shared.lsrk','lead/url.lsrk']:
        assert (Path('../../contract/types')/path).read_bytes() == (Path('vendor/contract')/Path(path).name).read_bytes()
    stage['sha256'] = hashlib.sha256(Path('sanitize.lsrk').read_bytes()).hexdigest()
    for f in Path('vendor').rglob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    src = work/'sanitize.lsrk'
    shutil.copyfile('sanitize.lsrk',src)
    for target in ['native64','wasm32']:
        result = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert result['lean_certify_ok'] and result['ok']
        a = result['lean_approved_sites']
        stage[target]=dict(approved=a,residual=result['lean_total_sites']-a)
    native = run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libsanitize.a')
    wasm = run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'sanitize.wasm')
    for target, log in [('native64',native),('wasm32',wasm)]:
        a,t = map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]['full_graph'] = dict(approved=a,residual=t-a)
    stage = evidence['rung2'] = dict(commands=[])
    if mode=='assigned':
        from integration import bindings, integrate
        stage = evidence['rung3'] = evidence.pop('rung2')
        bindings(run)
        integrate(stage,clean,assigned=True)
        if not stage['complete']:
            from controls import compare_failures
            compare_failures(stage,clean)
        (work/'assigned.json').write_text(json.dumps(evidence,indent=2))
        if not stage['complete']:
            raise RuntimeError('Assigned integration did not pass. See oracle/failures.')
        return
    if mode=='bench':
        return benchmark()
    if mode not in ['k','audit']:
        args = harvest()
    if mode=='harvest': return
    if mode!='native':
        replay(src)
    if mode in ['native','check','vectors']:
        from integration import bindings
        from differential import compare
        bindings(run)
        compare(stage,run,args)
    if mode=='native':
        (work/'native.json').write_text(json.dumps(evidence,indent=2))
        return
    from audit import targeted, audit
    targeted(stage,run)
    if mode=='k':
        return
    if mode=='audit':
        audit(stage,clean,1000)
        return
    if mode=='vectors':
        audit(stage,clean,40)
        return
    from concurrent.futures import ThreadPoolExecutor
    from integration import integrate
    from controls import compare_failures
    mutations = stage['mutations'] = dict(commands=[])
    stage = evidence['rung3'] = dict(commands=[])
    with ThreadPoolExecutor(max_workers=1) as pool:
        sweep = pool.submit(audit,mutations,clean,1000)
        try:
            integrate(stage,clean)
            if not stage['complete']:
                compare_failures(stage,clean)
        finally:
            sweep.result()
    if not stage['complete']:
        raise RuntimeError('Integration did not pass. See rung3 and oracle/failures.')


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        evidence['failure'] = clean(str(error) or repr(error))
        raise
    finally:
        if mode=='check':
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
