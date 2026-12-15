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
evidence = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
stage = evidence['rung1'] = dict(commands=[])


def clean(s):
    for k in ['LASER', 'RUST_TREE', 'TMPDIR', 'CARGO_TARGET_DIR', 'HOME']:
        if env.get(k):
            for value in (env[k], str(Path(env[k]).resolve())):
                s = s.replace(value, '$'+k)
    return s


def run(*cmd, reject=False, **kwargs):
    label = clean(shlex.join(list(map(str, cmd))))
    stage['commands'].append(label)
    print(label[:150], flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-2000:]+p.stderr[-3000:])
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
    args += ['--extern','exact_static_web='+packages['exact_static_web']]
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
    run('rustc','oracle/harvest.rs',*libs(),'-o',work/'harvest',env=settings)
    vectors = run(work/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest':
        path.write_text(vectors)
    assert vectors==path.read_text()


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
    run('python3','../../base/refresh.py','vendor/base')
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
    if mode=='bench':
        return benchmark()
    if mode!='k':
        harvest()
    if mode=='harvest': return
    replay(src)
    if mode!='k':
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')


main()
