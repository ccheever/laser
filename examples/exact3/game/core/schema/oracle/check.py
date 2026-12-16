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

from audit import join, fixtures, scan, check_base

from toolchain import binaries, linker, pin

library = join(root.parent,root)
Path('schema.lsrk').write_text(library)
evidence = dict(host=platform.platform(), compiler=pin('compiler-pin', 'K_PIN', 'LASER_PIN', 'COMPILER_PIN'),
                exact3=pin('exact3-pin', 'EXACT3_PIN'), binaries=binaries(), library_scan=scan(library), base=check_base(root))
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
assert binaries() == evidence['binaries'], 'Compiler or checker changed during build'
if mode=='build':
    print(lean)
    sys.exit()

evidence['native_linker'] = linker(work)
# Also compile the production body through real K sibling imports. The
# compiler requires regular files in the same directory on each host.
payload = (root.parent/'shared/payload.lsrk').read_bytes()
Path('payload.lsrk').write_bytes(payload)
resource = (here/'resource_import.txt').read_text() + (root/'resource.lsrk').read_text()
cases = (here/'resource_test.lsrk').read_text()
Path('resource.lsrk').write_text(resource+cases)
imported = run(laser,'test','resource.lsrk','--target=native64',log='resource.log')
count = cases.count('pub fn test_gc_')
assert count and f'{count}/{count} passed' in imported
run(laser,'build','resource.lsrk','--target=wasm32','--release','-o','resource.wasm',log='resource-wasm.log')
from hashlib import sha256
evidence['payload_import'] = dict(native=count, wasm_build=True, sha256=sha256(payload).hexdigest())
from providers import imports, compare_games, sessions, declarations
evidence['closed_import'] = imports(root,'closed',['registration.lsrk','rebuild.lsrk'],'shape.py')
evidence['scalar_import'] = imports(root,'scalar',['argwire.lsrk'],'wire_provider.py')
evidence['makers_import'] = imports(root,'makers',['capability.lsrk','boundary.lsrk','capwire.lsrk','factory.lsrk'],'wire_provider.py')
evidence['declared_import'] = imports(root,'declared',['kind.lsrk','versions.lsrk','detached.lsrk','page_layout.lsrk','columnkind.lsrk','rowread.lsrk','gdr_fields.lsrk','gdr_codec.lsrk','gdr_construct.lsrk','gdr_core.lsrk','records.lsrk','shapes.lsrk','values.lsrk'],None)
evidence['windows_import'] = imports(root,'windows',['versions.lsrk','fetch.lsrk','effective.lsrk','markcache.lsrk','gameterms.lsrk','loan.lsrk','slot.lsrk'],None)
evidence['captured_import'] = imports(root,'captured',['payload.lsrk','capture.lsrk'],'capture_provider.py')
evidence['paged_import'] = imports(root,'paged',['pagehash.lsrk'],'pagehash_provider.py')
evidence['retained_import'] = imports(root,'retained',['versions.lsrk','records.lsrk','shapes.lsrk','values.lsrk'],None)
evidence['catalog_import'] = imports(root,'catalog',['kind.lsrk','page_layout.lsrk','columnkind.lsrk','payload.lsrk','resourcewire.lsrk','records.lsrk','shapes.lsrk','resourceinfo.lsrk'],'wire_provider.py')
evidence['observations_import'] = imports(root,'observations',['recording.lsrk'],'recording_provider.py')
evidence['sections_import'] = imports(root,'sections',['parsed.lsrk'],'save_provider.py')
game = Path(env['RUST_TREE'])/'game'
evidence['rustc'] = run('rustc','--version',cwd=game).strip()
assert evidence['rustc'].startswith('rustc 1.100.1 '), evidence['rustc']
env['CARGO_PROFILE_DEV_DEBUG']='0'
env['CARGO_BUILD_BUILD_DIR']=str(target/'schema-build')
profile = ['--release'] if mode=='bench' else []
artifacts = run('cargo','build',*profile,'--offline','--locked','-p','exact-game-core','-p','exact-game-drift','--message-format=json',cwd=game,log='cargo.log')
files = {Path(f) for line in artifacts.splitlines() if line.startswith('{') for f in json.loads(line).get('filenames',[])}
paths = {f.parent for f in files}
rust = ['rustc','--edition=2021']+['-Ldependency='+str(p) for p in paths]
for name in ['exact_game_core','exact_game_drift']:
    lib = next(f for f in files if f.name=='lib'+name+'.rlib')
    rust += ['--extern',f'{name}={lib}']
env['CARGO_PKG_NAME']='schema-oracle'
if mode=='bench':
    env['SCHEMA_ABI']=str(work/'abi/schema.rs')
    run(*rust,'-O','-C','overflow-checks=yes','-C','codegen-units=1','-Lnative='+str(work),
        '-lstatic=schema',here/'bench.rs','-o',work/'bench',cwd=game)
    print(run('./bench',log='bench.csv'))
    sys.exit()
env['SCHEMA_ABI']=str(work/'abi/schema.rs')
evidence['closed_registration'] = compare_games(root, rust, game)
evidence["sessions"] = sessions(root, rust, game)
evidence["declarations"] = declarations(root, rust, game)
from providers import catalog
from providers import paged
evidence['paged_hashes'] = paged(root, rust, game)
evidence['catalog'] = catalog(root, rust, game)
for name in ['stock','compare']:
    flags=['--cfg','schema_compare','-Lnative='+str(work),'-lstatic=schema'] if name=='compare' else []
    run(*rust,*flags,here/'limits.rs','-o',work/name,cwd=game,log=name+'-build.log')
    run('./'+name,log=name+'.log')
assert Path('stock.log').read_bytes()==Path('compare.log').read_bytes()
run(*rust,here/'harvest.rs','-o',work/'oracle',cwd=game)
with open('panics.log','w') as err:
    vectors = subprocess.check_output(['./oracle'],text=True,stderr=err)
from extract import harvest_values
vectors += harvest_values(run,rust,work,here,game)
with open("denials.log","w") as err:
    vectors += subprocess.check_output(["./oracle","marks"],text=True,stderr=err)
Path('vectors.txt').write_text(vectors)
assert vectors == (here/'vectors.txt').read_text(), 'Rust answers changed'
from replay import generate
tests = generate(vectors)
private = fixtures(root)
total = len(tests)+private.count('pub fn test_gc_')
test = private+'\n'.join(tests)
evidence['replay_scan']=scan(library+test)
Path('replay.lsrk').write_text(library+test)
log = run(laser,'test','replay.lsrk','--target=native64','--native-timeout-ms','3600000',log='tests.log')
print(log[-300:])
assert f'{total}/{total} passed' in log
portable=(library+test).replace('pub fn test_gc_','@export_abi\npub fn test_gc_')
Path('portable.lsrk').write_text(portable)
wasm=run(laser,'build','portable.lsrk','--lean','--target=wasm32','--release','-o','replay.wasm',log='wasm.log')
print(run('node',here/'wasm.mjs',str(total),log='node.log'),flush=True)
evidence['rung2'] = dict(commands=[
    'cargo build --offline --locked -p exact-game-core -p exact-game-drift',
    'rustc oracle/harvest.rs and rustc --test cases.rs, compare oracle/vectors.txt',
    'laser test replay.lsrk --target=native64 --native-timeout-ms 3600000',
    'laser build portable.lsrk --lean --target=wasm32 --release -o replay.wasm',
    'node oracle/wasm.mjs '+str(total),'laser test mutants_N.lsrk --target=native64'],
    vectors=len(tests),private=total-len(tests),three_arm=total,wasm=total,
    cases=re.search(r'test result: .*',Path('cases.log').read_text())[0].split('finished')[0].strip(),
    by_operation={key:sum(line.split()[0]==key for line in vectors.splitlines()) for key in sorted({line.split()[0] for line in vectors.splitlines()})})
Path('differential.json').write_text(json.dumps(evidence,indent=2))
from fuzz import check_fuzz
Path('generated.json').write_text(json.dumps(check_fuzz()))
subprocess.run([sys.executable,here/'adapter/test.py'],check=True)
subprocess.run([sys.executable,here/'mutate.py'],check=True)
subprocess.run([sys.executable,here/'receipt.py'],check=True)
