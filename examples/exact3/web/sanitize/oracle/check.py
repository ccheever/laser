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
    src = (Path(env['RUST_TREE'])/'web/src/sanitize_tests.rs').read_text()
    inputs = re.findall(r'escape_inline_script\((".*?")\)',src.split('fn is_ident_byte')[0])
    assert len(inputs)==2
    inputs += ['""','"<"','">"','"-->"','"- >"','"é"','"\\u{2028}"','"\\u{2029}"','"\\u{202a}"']
    (work/'inputs').write_text('&['+','.join(inputs)+']')
    run('rustc','oracle/harvest.rs',*libs(),'-o',work/'harvest',env=dict(env,SCRIPT_INPUTS=str(work/'inputs')))
    vectors = run(work/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest':
        path.write_text(vectors)
    assert vectors==path.read_text()


def lit(h):
    return 'b"'+''.join('\\x%02x'%c for c in bytes.fromhex(h))+'"'


def replay(src):
    tests = [Path('oracle/replay.lsrk').read_text()]
    for idx, row in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        op, s, answer = row.split('\t')
        tests.append(f'pub fn test_web_sanitize_{idx}() -> bool:\n\tfacets fuel\n\treturn web_sanitize_test(raw: {lit(s)}, expected: {lit(answer)})\n')
    path = work/'replay.lsrk'
    path.write_text(src.read_text()+'\n'+'\n'.join(tests))
    result = json.loads(run(laser,'test',path,'--json'))
    print(result,flush=True)
    assert result['ok'] and result['passed']==path.read_text().count('pub fn test_web_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'], arms=result['arms'],vectors=len(tests)-1)
    path.write_text(path.read_text().replace('u003c','u003d',1))
    refused = json.loads(run(laser,'test',path,'--json',reject=True))
    assert refused['failed']>0
    stage['refused']=['script opening delimiter']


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
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libsanitize.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'sanitize.wasm')
    stage = evidence['rung2'] = dict(commands=[])
    if mode=='bench':
        return benchmark()
    if mode!='k':
        harvest()
    replay(src)
    if mode!='k':
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')


main()
