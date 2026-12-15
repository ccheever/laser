"""Rebuild the K library, Rust oracle, differential suite and integrated tests."""
from join import library, src
from harvest import fixtures
from integrate import prepare
from suite import suite
from mutate import mutations
from boundaries import check as boundaries
import gzip, hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('lower_term_bench' if sys.argv[1:] == ['bench'] else 'lower_term')
work.mkdir(exist_ok=True, parents=True)
oracle = src/'oracle'
env.update(TMPDIR=str(work), K_ABI=str(work/'abi'), K_WORK=str(work), ORACLE=str(oracle))
laser = env['LASER']
commands = []
def run(*args, cwd=work, log):
    command = shlex.join(map(str,args))
    for path, label in [(laser,'laser'),(str(src),'term'),(str(work),'$K_WORK'),(str(tree),'$RUST_TREE'),(str(target),'$CARGO_TARGET_DIR')]:
        command = command.replace(path,label)
    commands.append(command)
    print(log,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3000:])
        sys.exit(f'{log} failed with {p.returncode}')
    return p.stdout

pins = {}
for key, name in [('laser','compiler-pin'),('exact3','exact3-pin')]:
    pin = Path(env['KPORT'])/name if 'KPORT' in env else None
    pins[key] = pin.read_text().strip() if pin and pin.exists() else env[key.upper()+'_PIN']
ev = dict(pins=pins,host=platform.platform(),rust=run('rustc','--version',log='rust').strip(),
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
source = library()
(work/'term.lsrk').write_text(source)
run(laser,'build','term.lsrk','--release','--lean','--static-lib','libterm.a','--emit-abi','abi',log='native')
names = ['contract-lower','contract-syntax','contract-analyze','contract-types','exact-plan','exact-kernel-style']

def driver(file, *options):
    run('cargo','build','--offline','--locked','--release',*[x for name in names for x in ('-p',name)],cwd=tree,log='reference')
    deps = ['-L',f'dependency={target}/release/deps']
    for d in sorted(target.glob('release/build/*/*/out')):
        deps.extend(['-L',f'dependency={d}'])
    for name in names:
        name = name.replace('-','_')
        deps.extend(['--extern',f'{name}={target}/release/lib{name}.rlib'])
    run('rustc','--edition=2024','-O','-C','panic=abort','-C','lto=thin',oracle/(file+'.rs'),
        *deps,*options,'-o',file,log='driver')

if sys.argv[1:] == ['bench']:
    driver('vectors','--cfg','bench','-L','.','-l','static=term')
    print('SiteBound admission over 62 rows x 20000 loops, admitted counts / Rust ns / K ns')
    print(run('/usr/bin/time',*(['-l'] if sys.platform=='darwin' else ['-f','peak_rss_kib=%M']),work/'vectors',cwd=tree,log='bench'))
    sys.exit(0)

verify = run(laser,'verify','term.lsrk','--lean',log='lean')
approved,total = map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
exports = ['check','check_warnings','site_bound_holds_for_all_admitted_values']
run(laser,'build','term.lsrk','--target=wasm32','--release','--lean',
    *[x for name in exports for x in ('--wasm-export','laser_cl_termination_'+name)],log='wasm')
ev['rung1'] = dict(commands=commands[:],approved=approved,residual=total-approved,sha256=hashlib.sha256(source.encode()).hexdigest())
commands.clear()
(work/'fixtures.rs').write_text(fixtures(tree))
driver('plans','--cfg','oracle')
limits = run(work/'plans','--limits',cwd=tree,log='limits')
assert limits==(oracle/'limits.txt').read_text()
raw = run(work/'plans',cwd=tree,log='plans')
assert raw.encode()==gzip.decompress((oracle/'plans.gz').read_bytes())
(work/'plans.txt').write_text(raw)
run('rustc','--edition=2024',oracle/'replay.rs','-L','.','-l','static=term','-o','replay',log='link')
native = run('./replay',log='replay')
sites = int(native.splitlines()[-1].split()[0])
wasm = run('node',oracle/'wasm.js','term.wasm',oracle/'limits.txt',log='wasm-replay')
assert wasm.strip()==f'{sites} Wasm sites'
tests = suite(raw)
(work/'parity.lsrk').write_text(source+tests)
result = run(laser,'test','parity.lsrk',log='parity')
print(result[-240:],flush=True)
count = tests.count('pub fn test_')
assert f'{count}/{count} passed' in result
rows = mutations(work/'mutations')
env['TMPDIR'] = str(work)
commands.append('python3 -B term/oracle/mutate.py $K_WORK/mutations (kmutate --max 1 --seed 1254 per file)')
targeted = boundaries(work/'boundaries')
commands.append('python3 -B term/oracle/boundaries.py $K_WORK/boundaries')
ev['rung2'] = dict(commands=commands[:],targeted_refusals=targeted,limits=len(limits.splitlines()),plans=len(raw.splitlines()),
                   sites_per_native_and_wasm=sites,three_arm_tests=count,
                   three_arm_plans=count-len(limits.splitlines())-(oracle/'private.lsrk').read_text().count('pub fn test_'),
                   mutations=rows,refused=sum(row[-1]=='refused' for row in rows))
commands.clear()
repo = prepare(tree,work)
commands.append('python3 -B term/oracle/integrate.py $K_WORK')
env['EXACT_ROOT'] = str(repo)
ev['integration_root'] = '$K_WORK/integrated'
def cargo(label,name,*options, ignored=False):
    marker = work/(label+'.trace')
    marker.unlink(missing_ok=True)
    env['TERM_TRACE']=str(marker)
    output=run('cargo','test','--offline','--locked','-p',name,*options,'--no-fail-fast','--',
               *(['--ignored','--test-threads=1'] if ignored else ['--test-threads=2']),cwd=repo,log=label)
    counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',output)
    assert counts and sum(int(p) for p,i in counts)>0
    if label in ('lower','cli','cli_lib'):
        assert marker.exists()
    return dict(passed=sum(int(p) for p,i in counts),ignored=sum(int(i) for p,i in counts),invoked_pass=marker.exists())

ev['rung3'] = dict(commands=commands,lower=cargo('lower','contract-lower'),
    wide=cargo('wide','contract-lower','--test','operand_limits',ignored=True),
    dependent=cargo('origin','exact-engine-origin'),
    cli_library=cargo('cli_lib','contract','--lib'),
    cli_termination=cargo('cli','contract','--test','termination_coverage'))
print(ev['rung3'])
(src/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
