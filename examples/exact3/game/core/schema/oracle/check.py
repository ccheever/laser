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
if 'record GDReader:' not in base:
    delivery = root.parent/'delivery'
    base += ''.join((delivery/p).read_text()+'\n' for p in (delivery/'join').read_text().splitlines() if p in ('reader.lsrk','vendor/game/data/codec.lsrk','vendor/game/data/shape.lsrk'))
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
profile = ['--release'] if mode=='bench' else []
artifacts = run('cargo','build',*profile,'--offline','--locked','-p','exact-game-core','-p','exact-game-drift','--message-format=json',cwd=game,log='cargo.log')
paths = {Path(f).parent for line in artifacts.splitlines() if line.startswith('{') for f in json.loads(line).get('filenames',[])}
libs = target/('release' if profile else 'debug')
rust = ['rustc','--edition=2021']+['-Ldependency='+str(p) for p in paths]
for name in ['exact_game_core','exact_game_drift']:
    rust += ['--extern',f'{name}={libs}/lib{name}.rlib']
env['CARGO_PKG_NAME']='schema-oracle'
if mode=='bench':
    env['SCHEMA_ABI']=str(work/'abi/schema.rs')
    run(*rust,'-O','-C','overflow-checks=yes','-C','codegen-units=1','-Lnative='+str(work),
        '-lstatic=schema',here/'bench.rs','-o',work/'bench',cwd=game)
    print(run('./bench',log='bench.csv'))
    sys.exit()
run(*rust,here/'harvest.rs','-o',work/'oracle',cwd=game)
with open('panics.log','w') as err:
    vectors = subprocess.check_output(['./oracle'],text=True,stderr=err)
from extract import harvest_values
vectors += harvest_values(run,rust,work,here,game)
Path('vectors.txt').write_text(vectors)
assert vectors == (here/'vectors.txt').read_text(), 'Rust answers changed'
from replay import generate
tests = generate(vectors)
vendor=root/'vendor/game/data'
private = 'record GDSeq:'+ (vendor/'types.lsrk').read_text().split('record GDSeq:')[1].split('record GDHint:')[0]
private += ''.join((vendor/(name+'.lsrk')).read_text()+'\n' for name in ['wire','fixed','slots','view'])
private += (here/'private.lsrk').read_text()
total = len(tests)+private.count('pub fn test_gc_')
test = private+'\n'.join(tests)
Path('replay.lsrk').write_text(base+lib+test)
log = run(laser,'test','replay.lsrk','--target=native64',log='tests.log')
print(log[-300:])
assert f'{total}/{total} passed' in log
portable=(base+lib+test).replace('pub fn test_gc_','@export_abi\npub fn test_gc_')
Path('portable.lsrk').write_text(portable)
wasm=run(laser,'build','portable.lsrk','--lean','--target=wasm32','--release','-o','replay.wasm',log='wasm.log')
print(run('node',here/'wasm.mjs',str(total),log='node.log'),flush=True)
evidence['rung2'] = dict(commands=[
    'cargo build --offline --locked -p exact-game-core -p exact-game-drift',
    'rustc oracle/harvest.rs and rustc --test cases.rs, compare oracle/vectors.txt',
    'laser test replay.lsrk --target=native64',
    'laser build portable.lsrk --lean --target=wasm32 --release -o replay.wasm',
    'node oracle/wasm.mjs '+str(total),'laser test mutants_N.lsrk --target=native64'],
    vectors=len(tests),private=total-len(tests),three_arm=total,wasm=total,
    cases=re.search(r'test result: .*',Path('cases.log').read_text())[0].split('finished')[0].strip(),
    by_operation={key:sum(line.split()[0]==key for line in vectors.splitlines()) for key in sorted({line.split()[0] for line in vectors.splitlines()})})
Path('differential.json').write_text(json.dumps(evidence,indent=2))
subprocess.run([sys.executable,here/'adapter/test.py'],check=True)
subprocess.run([sys.executable,here/'mutate.py'],check=True)
subprocess.run([sys.executable,here/'receipt.py'],check=True)
