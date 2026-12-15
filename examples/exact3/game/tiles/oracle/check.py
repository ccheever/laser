import hashlib, shutil, json, os, platform, re, subprocess, sys
from pathlib import Path
s=Path(os.environ['S']).resolve()
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
def run(*cmd, cwd=s, fail=False, env=None):
    p=subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

compiler_hash=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()

from seed import source
src=source()
from mutate import declarations
declarations(src)  # Reject duplicate declarations even in build-only mode.
(s/'tiles.lsrk').write_text(src)
lean=json.loads(run(laser,'verify','tiles.lsrk','--lean','--json'))
assert lean['ok'] and lean['lean_certify_ok']
run(laser,'build','tiles.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libtiles.a')
if mode=='build': sys.exit()
game=Path(os.environ['RUST_TREE']).resolve()/'game'
cargo=['cargo','build','--offline','--locked','--release','-p','exact-game-tiles','--message-format=json']
def libraries(command, cwd=game, env=None):
    args=[]
    for line in run(*command,cwd=cwd,env=env).splitlines():
        if not line.startswith('{'): continue
        a=json.loads(line)
        if a['reason']=='compiler-artifact': args+=['-L','dependency='+str(Path(a['filenames'][0]).parent)]
        if a['reason']=='compiler-artifact' and a['target']['name'] in ['libm','exact_game_tiles','exact_game_core','exact_game_collide','exact_game_render_core','exact_game_2d','exact_game_asset',
                'exact_game_physics_kinematic','exact_game_scenario','exact_game_spatial']:
            lib=Path(a['filenames'][0])
            args+=['-L',str(lib.parent), '--extern',a['target']['name']+'='+str(lib)]
    return args
args=libraries(cargo)
run('rustc','--edition=2021','-O','-C','overflow-checks=yes',Path('oracle/main.rs').resolve(),*args,
    '-L',s,'-lstatic=tiles','-o',s/'oracle',cwd=game)
if mode=='bench':
    print(run('./oracle','bench'),end='')
    sys.exit()
if mode in ('generated','check'):
    generated=json.loads(run(s/'oracle','generated',cwd=game))
    print("Generated comparison",generated,flush=True)
    for endpoint in ['text','spell','save','cell']:
        assert generated[endpoint]>=1_000_000,endpoint
    assert 0<generated['text_ok']<generated['text'] and 0<generated['save_ok']<generated['save']
    if mode=='generated': sys.exit()
debug=[arg for arg in cargo if arg!='--release']
if mode in ('skips','harvest','replay'):
    # No --example or test targets here. Their GPU dev-dependencies may
    # be unavailable offline even when every library used here is cached.
    libs=debug+['--lib','-p','exact-game-physics-kinematic','-p','exact-game-scenario','-p','exact-game-spatial']
    debug_args=libraries(libs)
    # The fixture's components! registration uses the package name.
    fixture_env=dict(os.environ,CARGO_PKG_NAME='exact-game-tiles')
    run('rustc','--edition=2021',game/'tiles/examples/fixture.rs',*debug_args,
        '-o',s/'stock-fixture',cwd=game,env=fixture_env)
    os.environ['GT_FIXTURE']=run(s/'stock-fixture',cwd=game)
    if mode=='skips':
        from skips import skips
        run('rustc','--edition=2021',Path('oracle/witness.rs').resolve(),*debug_args,'-o',s/'witness',cwd=game)
        stock=subprocess.check_output([s/'witness'],cwd=game,stderr=subprocess.PIPE)
        subprocess.run([sys.executable,'oracle/overlay.py'],check=True)
        def compile_drivers(tree, out, env):
            args=libraries(libs,tree,env)
            out.mkdir(exist_ok=True)
            for name in ('witness','formatted','arrival'):
                src='witness/main.rs' if name=='witness' else name+'.rs'
                run('rustc','--edition=2021',tree/'tiles/examples'/src,*args,'-L',s,
                    '-lstatic=tiles','-o',out/name,cwd=tree,env=dict(env,CARGO_PKG_NAME='exact-game-tiles'))
        result=skips(s,s/'reference/game',s/'drivers',stock,compile_drivers)
        sys.exit(0 if result['passed'] else 1)
else:
    os.environ['GT_FIXTURE']=run('cargo','run','--quiet','--offline','--locked','-p','exact-game-tiles','--example','fixture',cwd=game)
    debug_args=libraries(debug)
vectors=run(s/'oracle',cwd=game)
run('rustc','--edition=2021',Path('oracle/work.rs').resolve(),*debug_args,'-o',s/'work',cwd=game)
vectors+=run(s/'work',cwd=game)
if mode=='harvest': Path('oracle/vectors.lsrk').write_text(vectors)
assert Path('oracle/vectors.lsrk').read_text()==vectors, 'Rust vectors changed. Review with ./check.sh harvest'
vectors=Path('oracle/replay.lsrk').read_text()+'\n'+vectors
tests=re.findall(r'pub fn (test_\w+)\(',vectors)
suite=src+'\n'+vectors
(s/'suite.lsrk').write_text(suite)
print(run(laser,'test','suite.lsrk')[-300:])
wasm=suite+'\n@export_abi\npub fn gt_run() -> u32:\n'
for i,t in enumerate(tests,1): wasm+=f'\tif not {t}(): return {i}\n'
(s/'wasm.lsrk').write_text(wasm+'\treturn 0\n')
run(laser,'build','wasm.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=4194304','-o','suite.wasm')
run('node',Path('oracle/wasm.mjs').resolve())
if mode in ('harvest','replay'): sys.exit()
# The two mutation workers share the four-process budget with either
# the two survey workers or, later, the two Cargo build jobs.
run('rustc','--edition=2021',Path('oracle/witness.rs').resolve(),*debug_args,'-o',s/'witness',cwd=game)
(s/'stock-witness').write_bytes(subprocess.check_output([s/'witness'],cwd=game,stderr=subprocess.PIPE))
scan=subprocess.Popen(['oracle/seed.sh'])
from mutate import mutate
killed=mutate(src,vectors,laser,s,Path('oracle/mutations.tsv').read_text().splitlines())
evidence=dict(exact3=os.environ['EXACT3_PIN'],compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
    compiler_sha256=compiler_hash,
    rustc=run('rustc','--version',cwd=game).strip(),
    host=platform.platform(),rung1=dict(commands=['laser verify tiles.lsrk --lean --json','laser build tiles.lsrk --release --lean --emit-abi abi --static-lib libtiles.a'],
    functions=lean['total_fns'],approved=lean['lean_approved_sites'],residual=lean['lean_total_sites']-lean['lean_approved_sites']),
    rung2=dict(commands=[' '.join(cargo),' '.join(debug),'rustc -O oracle/main.rs','rustc oracle/work.rs','./work','cargo run --quiet --offline --locked -p exact-game-tiles --example fixture','./oracle','laser test suite.lsrk','laser test fault.lsrk','laser build wasm.lsrk --release --lean --target=wasm32 --wasm-ld-arg -zstack-size=4194304 -o suite.wasm','node oracle/wasm.mjs'],tests=tests,per_arm=len(tests),refused=killed,wasm=len(tests)))
evidence['rung2']['generated']=generated
evidence['rung2']['commands'].append('./oracle generated')
evidence["libm_platform"]={row[0]:dict(inputs=int(row[1]),different=int(row[2]),maximum_ulp=int(row[3])) for row in (line.split() for line in (s/"platform.txt").read_text().splitlines())}
from survey import survey
from integrate import integrate
evidence['rung3']=integrate(s,game)
scan_status=scan.wait()
evidence['survey']=survey(s)
evidence['survey']['exit']=scan_status
assert compiler_hash==hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if not evidence['rung3']['passed']:
    print('Integration failed. See evidence.json and oracle/*-failures.txt')
    sys.exit(1)
if not evidence['survey']['passed']:
    sys.exit('Mutation survey contains a timeout or an unexplained survivor.')
