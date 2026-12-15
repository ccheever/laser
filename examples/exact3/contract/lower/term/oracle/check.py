from join import library, src
import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / 'lower_term'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
env['K_ABI'] = str(work/'abi')
oracle = src/'oracle'
bench = sys.argv[1:] == ['bench']
laser = env['LASER']
commands = []
def run(*args, cwd=work, fail=False, log='command'):
    cmd = ' '.join(map(str,args)).replace(str(src),'term').replace(str(target),'$CARGO_TARGET_DIR').replace(laser,'laser')
    commands.append(cmd)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if bool(p.returncode) != fail:
        print(p.stdout[-3000:])
        sys.exit(f'{log} unexpected return {p.returncode}')
    return p.stdout

pins = {}
for key, name in [('laser','compiler-pin'),('exact3','exact3-pin')]:
    pins[key] = (Path(env['KPORT'])/name).read_text().strip() if 'KPORT' in env else env[key.upper()+'_PIN']
ev = dict(pins=pins,host=platform.platform(),rust=run('rustc','--version').strip())
source = library()
(work/'term.lsrk').write_text(source)
verify = run(laser,'verify','term.lsrk','--lean',log='lean')
approved,total = map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
run(laser,'build','term.lsrk','--release','--lean','--static-lib','libterm.a','--emit-abi','abi',log='native')
run(laser,'build','term.lsrk','--target=wasm32','--release','--lean','--wasm-export','laser_cl_termination_site_bound_holds_for_all_admitted_values',log='wasm')
ev['rung1'] = dict(commands=commands[:],approved=approved,residual=total-approved,sha256=hashlib.sha256(source.encode()).hexdigest())
commands.clear()
names = ['contract-lower','contract-syntax','contract-analyze','contract-types','exact-plan','exact-kernel-style']
profile = 'release' if bench else 'debug'
run('cargo','build','--offline','--locked',*(['--release'] if bench else []),*[x for name in names for x in ('-p',name)],cwd=tree,log='reference')
deps = ['-L',f'dependency={target}/{profile}/deps']
for d in sorted(target.glob(profile+"/build/*/*/out")):
    deps.extend(["-L",f"dependency={d}"])
for name in names:
    name = name.replace('-','_')
    deps.extend(['--extern',f'{name}={target}/{profile}/lib{name}.rlib'])
run('rustc','--edition=2024','-O',oracle/'vectors.rs',*deps,*(['-C','panic=abort','-C','lto=thin','--cfg','bench','-L','.','-l','static=term'] if bench else []),'-o','vectors',log='driver')
if bench:
    print('admitted counts / Rust ns / K ns')
    print(run('/usr/bin/time',*(['-l'] if sys.platform=='darwin' else ['-f','peak_rss_kib=%M']),work/'vectors',cwd=tree,log='bench'))
    sys.exit(0)
raw = run(work/'vectors',cwd=tree,log='limits')
vectors = oracle/'limits.txt'
if vectors.exists(): assert raw==vectors.read_text()
else: vectors.write_text(raw)
tests = ''
for i,row in enumerate(raw.splitlines()):
    tag,n,want = row.split()
    tests += f'\npub fn test_cl_term_limit_{i}() -> bool:\n  return cl_termination_site_bound_holds_for_all_admitted_values(tag: {tag}, steps: {n})=={want}\n'
def parity(code,name,fail=False):
    (work/(name+'.lsrk')).write_text(code+tests)
    return run(laser,'test',name+'.lsrk',fail=fail,log=name)
print(parity(source,'parity')[-240:])
assert 'FAIL test_cl_' in parity(source.replace('steps<=','steps<'),'mutation',True)
ev['rung2'] = dict(commands=commands,vectors=len(raw.splitlines()),tests=tests.count('pub fn test_'),mutations_refused=1)
(src/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
