import os, platform, json, re, subprocess, sys
from pathlib import Path

env = os.environ
root = Path(env['SCHEMA_DIR'])
here = root/'oracle'
work = Path.cwd()
laser = env['LASER']
mode = sys.argv[1]
assert mode in ('build','check','bench')
target = Path(env['CARGO_TARGET_DIR'])

def run(*args, cwd=work, log=None, **kw):
    result = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,**kw)
    if log:
        Path(log).write_text(result.stdout)
    if result.returncode:
        print(result.stdout[-4000:])
        result.check_returncode()
    return result.stdout

def sources(folder, manifest):
    return ''.join((folder/p).read_text().rstrip()+'\n' for p in (folder/manifest).read_text().splitlines() if p and not p.startswith('#'))

def pin(name, default):
    f = Path(env.get('KPORT', '.'))/name
    return f.read_text().strip() if f.exists() else env.get(name.replace('-','_').upper(), default)

base = sources(root.parent,'base/join')
lib = sources(root,'join')
Path('schema.lsrk').write_text(base+lib)
evidence = dict(host=platform.platform(), compiler=pin('compiler-pin','dc92ac9bdf9c69cb80b57c2959c232341494323a'),
                exact3=pin('exact3-pin','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'))
lean = {}
for arch in ('native64','wasm32'):
    args = ['schema.lsrk','--lean','--target='+arch]
    data = json.loads(run(laser,'verify',*args,'--json',log=arch+'.json'))
    assert data['ok'] and data['verification_mode']=='lean4' and data['lean_certify_ok']
    approved = data['lean_approved_sites']
    lean[arch] = dict(approved=approved,residual=data['lean_total_sites']-approved)
    flags = ['--emit-abi','abi','--static-lib','libschema.a'] if arch=='native64' else ['-o','schema.wasm']
    run(laser,'build',*args,'--release',*flags,log=arch+'.log')
evidence['rung1'] = dict(commands=['laser verify schema.lsrk --lean --target=ARCH --json',
                                   'laser build schema.lsrk --lean --target=ARCH --release'],sites=lean)
if mode=='build':
    print(lean)
    sys.exit()

game = Path(env['RUST_TREE'])/'game'
env['CARGO_PROFILE_DEV_DEBUG']='0'
env['CARGO_BUILD_BUILD_DIR']=str(target/'schema-build')
artifacts = run('cargo','build','--offline','--locked','-p','exact-game-core','-p','exact-game-drift','--message-format=json',cwd=game,log='cargo.log')
paths = {Path(f).parent for line in artifacts.splitlines() if line.startswith('{') for f in json.loads(line).get('filenames',[])}
libs = target/'debug'
rust = ['rustc','--edition=2021']+['-Ldependency='+str(p) for p in paths]
for name in ['exact_game_core','exact_game_drift']:
    rust += ['--extern',f'{name}={libs}/lib{name}.rlib']
run(*rust,here/'harvest.rs','-o',work/'oracle',cwd=game)
vectors = run('./oracle',log='vectors.txt')
assert vectors == (here/'vectors.txt').read_text(), 'Rust answers changed'
tests = []
for i,line in enumerate(vectors.splitlines()):
    op, *v = line.split()
    if op=='policy':
        call = f'gc_schema_policy(hz: {v[0]}, rows: {v[1]})'
    elif op=='hz':
        call = 'gc_registration_tick_rate(gc_registration_new())'
    else:
        raise ValueError(line)
    tests.append(f'pub fn test_gc_schema_{i}() -> bool:\n\treturn {call}=={v[-1]}\n')
test = '\n'.join(tests)
Path('replay.lsrk').write_text(base+lib+test)
log = run(laser,'test','replay.lsrk','--target=native64',log='tests.log')
print(log[-300:])
assert f'{len(tests)}/{len(tests)} passed' in log
mutations = [('hz==0','hz==1'),('rows!=64','rows!=63'),('rows!=512','rows!=513'),('hz: 60','hz: 59')]
for i,(old,new) in enumerate(mutations):
    assert old in lib
    Path('mutant.lsrk').write_text(lib.replace(old,new,1)+test)
    res = subprocess.run([laser,'test','mutant.lsrk'],capture_output=True,text=True)
    report = res.stdout+res.stderr
    Path(f'mutant{i}.log').write_text(report)
    assert res.returncode and 'test_gc_' in report and 'passed' in report, report[:500]
evidence['rung2'] = dict(commands=['rustc oracle/harvest.rs and compare vectors.txt',
    'laser test replay.lsrk --target=native64','laser test mutant.lsrk'],vectors=len(tests),mutations=len(mutations))
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
