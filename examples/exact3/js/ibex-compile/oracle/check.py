import hashlib
import json
import os
import platform
from pathlib import Path
import shlex
import subprocess
import sys

from join import join

root = Path.cwd()
env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'jic'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
if 'RUST_TREE' in env:
    env['RUST_TREE']=str(Path(env['RUST_TREE']).resolve())
mode = sys.argv[1:] or ['all']
e = dict(host=platform.platform(), commands=[])

def run(*cmd, cwd=work):
    desc = shlex.join(map(str,cmd)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'$CRATE')
    desc = desc.replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(env.get('RUST_TREE','~NONE~'),'$RUST_TREE')
    if ' -L dependency=' in desc:
        desc = desc.split(' -L dependency=')[0]+' [Cargo dependency paths] -o '+str(cmd[-1]).replace(str(work),"$WORK")
    e['commands'].append(desc)
    print(desc,flush=True)
    try:
        return subprocess.check_output(cmd,cwd=cwd,text=True)
    except subprocess.CalledProcessError as err:
        print(err.output[-3000:])
        raise

def prepare():
    args = ['cargo','build','--offline','--locked','-p','exact-js-ibex-compile','--message-format=json']
    libs = {}
    paths = set()
    artifacts=run(*args,cwd=rust)
    for line in artifacts.splitlines():
        row = json.loads(line)
        if row['reason']=='compiler-artifact':
            for file in row['filenames']:
                if file.endswith(('.rlib','.so','.dylib')):
                    paths.add(Path(file).parent)
                    libs[row['target']['name']] = Path(file)
    # Keep the oracle and all its in-workspace admission code optimized.
    # Reuse the exact external dependency graph and flags selected by Cargo.
    paths.add(work)
    search = [arg for parent in sorted(paths) for arg in ('-L','dependency='+str(parent))]
    def links(names):
        return [arg for n in names.split() for arg in ('--extern',n+'='+str(libs[n]))]
    for part,deps in [('admit',''),('prelude','exact_js_admit exact_js_api'),('ibex-compile','exact_js_prelude exact_js_api ibex_compile')]:
        name='exact_js_'+part.replace('-','_')
        libs[name]=work/('lib'+name+'.rlib')
        run('rustc','--edition=2021','-O','--crate-name',name,'--crate-type=rlib',
            rust/'js'/part/'src/lib.rs',*links(deps),*search,'-o',libs[name])
    def compile_program(exe,source,*extra):
        run('rustc','--edition=2021','-O',root/'oracle'/source,*links('exact_js_ibex_compile exact_js_api'),
            *extra,*search,'-o',exe)
    return compile_program

from cases import cases

def replay(src):
    code=src+cases()
    (work/'replay.lsrk').write_text(code)
    try:
        r = json.loads(run(laser,'test','replay.lsrk','--json'))
    except subprocess.CalledProcessError as err:
        print(err.output[:4000])
        raise
    entry, = r['entries']
    assert r['ok'] and not r['entry_errors'] and not r['failed'] and entry['status']=='complete'
    assert entry['path']=='replay.lsrk' and r['passed']==len(entry['tests'])==code.count('fn test_')
    assert all(t['status']=='passed' for t in entry['tests'])
    e['arms']=r['arms']
    return r['passed']

src = join()
(work/'jic.lsrk').write_text(src)
if mode==['replay']:
    print(replay(src))
    sys.exit()
e['compiler'] = run(laser,'--version').strip()
e['compiler_pin'] = e['compiler'].split('git=')[1].split()[0]
if 'K_PIN' in env: assert e['compiler_pin']==env['K_PIN']
base = max(Path('../../base/snapshot').glob('[0-9]*'))
assert Path('vendor/base/text.lsrk').read_bytes()==(base/'text.lsrk').read_bytes()
print('base',base.name)
e['base_snapshot']=base.name
build = json.loads(run(laser,'build','jic.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libjic.a','--json'))
assert build['ok'] and build['verification_mode']=='lean4'
e['rung1'] = dict(approved=build['lean_approved'],residual=build['portable_k']['residual_sites'])
if mode==['build']:
    sys.exit()
rust = Path(env['RUST_TREE']).resolve()
source = rust/'js/ibex-compile/src/lib.rs'
env['JIC_SOURCE']=str(source)
env['ANDROID']=str(rust/'android/session/tests/ibex_carrier.rs')
env['APPLE']=str(rust/'apple/tests/ibex_carrier.rs')
e.update(rust_pin=env.get('EXACT3_PIN','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),rustc=run('rustc','--version').strip(),source_sha256=hashlib.sha256(source.read_bytes()).hexdigest())
assert e['rustc'].startswith('rustc 1.100.1 ')
assert e['source_sha256']=='cf9cb39f4cb477190dd9ae18ffacb75392af20547d85b129422572505e6237e8'
env['JIC_ABI']=str(work/'abi/jic.rs')
env['JIC_LIMIT']=str(work/'limit.rs')

def wasm():
    from mutate import suite
    (work/'suite.lsrk').write_text(suite(src+cases()))
    result=json.loads(run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
                          '--wasm-ld-arg=-zstack-size=1048576','-o','suite.wasm','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    run('node',root/'oracle/wasm.js')
    e['wasm_lean_approved']=result['lean_approved']
    return (src+cases()).count('fn test_')

if mode==['wasm']:
    print(wasm())
    sys.exit()
rustc=prepare()
rustc('measure','measure.rs','-L','native=.','-l','static=jic')
if mode==['bench']:
    from bench import benchmark
    benchmark(work)
    sys.exit()
assert mode==['all']
rustc('reference','reference.rs')
vectors=run('./reference')
(work/'vectors.tsv').write_text(vectors)
assert vectors==Path('oracle/vectors.tsv').read_text()
e['vectors']=len(vectors.splitlines())
e['three_arm_tests']=replay(src)
e['wasm_tests']=wasm()
assert e['wasm_tests']==e['three_arm_tests']
from seeds import mutations
e['commands'].append('oracle/seeds.py mutations via laser build --lean --dev and cc -ffp-contract=off')
e['refused_seeds']=mutations()
from survivors import recheck
e['commands'].append("kmutate FILE.lsrk --root . --run 'python3 -B oracle/mutate.py' --out TSV (archived samples)")
e['commands'].append("oracle/survivors.py recheck via laser build --lean --dev and cc -ffp-contract=off")
e['sweeps']=recheck()
n,a,b=map(int,run('./measure','generated').split())
assert n>=1000000 and a>0 and b>=2000
e['generated']=dict(per_public_method=n,admitted=a,byte_comparisons=b)
print(run('python3','-B',root/'oracle/integrate.py',cwd=root))
e['rung3']=json.loads((work/'integration.json').read_text())
from controls import controls
e['commands'].append('oracle/controls.py compare ./probe, each Rust substitution and each SKIP_JIC call')
e['refused_bypasses']=controls(work,rustc,run)
(work/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
print(e['three_arm_tests'],work/'evidence.json')
