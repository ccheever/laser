"""Rebuild the K library, Rust oracle, differential suite and integrated tests."""
from join import library, src, deps, sources, parts
from harvest import fixtures
from integrate import prepare, entries
from adapter_checks import install, skip_faults
from suite import suite
from mutate import mutations
from boundaries import check as boundaries
import gzip, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
if sys.argv[1:] not in ([],['bench'],['library'],['sample']):
    sys.exit('usage: check.sh [library|bench|sample]')
# Generated plans whose Rust answers are committed for the K-only replay.
SAMPLE = 20000
only_k = sys.argv[1:] == ['library']
tree = None if only_k else Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('lower_term' + ('_'+sys.argv[1] if sys.argv[1:] else ''))
work.mkdir(exist_ok=True, parents=True)
print('Outputs', work, flush=True)
env['CARGO_TARGET_DIR'] = str(target)
env['LASER_CACHE_DIR'] = str(Path(env['LASER_CACHE_DIR']).resolve())
oracle = src/'oracle'
env.update(TMPDIR=str(work), K_ABI=str(work/'abi'), K_WORK=str(work), ORACLE=str(oracle))
laser = shutil.which(env['LASER'])
if laser is None: sys.exit('LASER executable missing')
env['LASER'] = laser
commands = []
def run(*args, cwd=work, log):
    command = shlex.join(map(str,args))
    for path, label in [(laser,'laser'),(str(src),'term'),(str(work),'$K_WORK'),(str(target),'$CARGO_TARGET_DIR')]:
        command = command.replace(path,label)
    if tree:
        command = command.replace(str(tree),'$RUST_TREE')
    commands.append(command)
    print(log,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3000:])
        sys.exit(f'{log} failed with {p.returncode}')
    return p.stdout

pins = dict(laser=env.get('K_PIN') or env['LASER_PIN'])
if not only_k:
    pins['exact3'] = env['EXACT3_PIN']
ev = dict(pins=pins,host=platform.platform(),
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
if not only_k:
    ev['rust'] = run('rustc','--version',log='rust').strip()
# R13: every joined base file equals the newest published snapshot.
snapshots = sorted((src.parents[2]/'base/snapshot').glob('[0-9][0-9][0-9]'))
vendored = [(src.parent/(name+'.lsrk'),src.parent/'vendor/base') for name in deps if name.startswith('vendor/base/')]
vendored += [(src/name,src/'vendor/base') for name in sources if name.startswith('vendor/base/')]
ev['base'] = {}
for path,root in vendored:
    relative = path.relative_to(root)
    equal = [s.name for s in snapshots if (s/relative).is_file() and (s/relative).read_bytes()==path.read_bytes()]
    print(path.relative_to(src.parent),'equals snapshot',','.join(equal) or 'none',flush=True)
    assert snapshots[-1].name in equal, f'{path} is not snapshot {snapshots[-1].name}'
    ev['base'][str(path.relative_to(src.parent))] = snapshots[-1].name
source = library()
(work/'term.lsrk').write_text(source)
run(laser,'build','term.lsrk','--release','--lean','--static-lib','libterm.a','--emit-abi','abi',log='native')
names = ['contract-lower','contract-syntax','contract-analyze','contract-types','exact-plan','exact-kernel-style']

def driver(file, *options):
    output = run('cargo','build','--offline','--locked','--release','--message-format=json',
                 *[x for name in names for x in ('-p',name)],cwd=tree,log='reference')
    directories = set()
    libraries = {}
    for line in output.splitlines():
        if not line.startswith('{'):
            continue
        record = json.loads(line)
        if record.get('reason') != 'compiler-artifact':
            continue
        for filename in map(Path,record['filenames']):
            if filename.suffix in ('.rlib','.rmeta','.so','.dylib'):
                directories.add(filename.parent)
            if filename.suffix == '.rlib':
                libraries[record['target']['name']] = filename
    deps = []
    for directory in sorted(directories):
        deps.extend(['-L',f'dependency={directory}'])
    for package in names:
        name = package.replace('-','_')
        deps.extend(['--extern',f'{name}={libraries[name]}'])
    run('rustc','--edition=2024','-O','-C','panic=abort','-C','lto=thin',oracle/(file+'.rs'),
        *deps,*options,'-o',file,log='driver')

if sys.argv[1:] == ['bench']:
    driver('vectors','--cfg','bench','-L','.','-l','static=term')
    print('SiteBound admission over 62 rows x 20000 loops, admitted counts / Rust ns / K ns')
    print(run(shutil.which('time'),*(['-l'] if sys.platform=='darwin' else ['-f','peak_rss_kib=%M']),work/'vectors',cwd=tree,log='bench'))
    sys.exit(0)

verify = run(laser,'verify','term.lsrk','--lean',log='lean')
approved,total = map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
exports = ['check','check_warnings','plan_warnings','plan_warnings_mapped','append_warnings','warning_id','site_bound_holds_for_all_admitted_values','emit']
run(laser,'build','term.lsrk','--target=wasm32','--release','--lean',
    *[x for name in exports for x in ('--wasm-export','laser_cl_termination_'+name)],log='wasm')
ev['rung1'] = dict(commands=commands[:],approved=approved,residual=total-approved,sha256=hashlib.sha256(source.encode()).hexdigest())
if only_k:
    (work/'plans.txt').write_bytes(gzip.decompress((oracle/'plans.gz').read_bytes()))
    print(run('node',oracle/'wasm.js','term.wasm',oracle/'limits.txt',log='wasm-replay').strip())
    (work/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
    print('K library',work)
    sys.exit(0)
commands.clear()
(work/'fixtures.rs').write_text(fixtures(tree))
driver('plans','--cfg','oracle','-L','.','-l','static=term')
if sys.argv[1:] == ['sample']:
    # Maintenance: record Rust's answers for the committed generated sample.
    sample = run(work/'plans','--sample',str(SAMPLE),cwd=tree,log='sample')
    (oracle/'generated.gz').write_bytes(gzip.compress(sample.encode(),mtime=0))
    print('wrote',oracle/'generated.gz',len(sample.splitlines()),'plans')
    sys.exit(0)
limits = run(work/'plans','--limits',cwd=tree,log='limits')
assert limits==(oracle/'limits.txt').read_text()
raw = run(work/'plans',cwd=tree,log='plans')
assert raw.encode()==gzip.decompress((oracle/'plans.gz').read_bytes())
(work/'plans.txt').write_text(raw)
sample = run(work/'plans','--sample',str(SAMPLE),cwd=tree,log='sample')
assert sample.encode()==gzip.decompress((oracle/'generated.gz').read_bytes()), 'Rust answers differ from oracle/generated.gz'
(work/'generated.txt').write_text(sample)
run('rustc','--edition=2024',oracle/'replay.rs','-L','.','-l','static=term','-o','replay',log='link')
native = run('./replay','plans.txt','generated.txt',log='replay')
sites = int(native.splitlines()[-1].split()[0])
wasm = run('node',oracle/'wasm.js','term.wasm',oracle/'limits.txt','plans.txt','generated.txt',log='wasm-replay')
wasm_match = re.fullmatch(r'(\d+) Wasm sites, (\d+) capacity refusals retried',wasm.strip())
assert wasm_match and int(wasm_match[1])==sites, wasm
retried = int(wasm_match[2])
# R8: K's trunc, floor, ceil and fmod (base/libm 006) against the libm
# crate 0.2.16 on edge pairs and a million seeded pairs. Differences of
# the platform library from libm are recorded, never used as expected.
math = run('cargo','run','--offline','--locked','--release','--manifest-path',oracle/'math/Cargo.toml',log='math')
math_rows = {}
for line in math.strip().splitlines()[-4:]:
    name,count,platform_differences,max_ulp = line.split()
    assert int(count)>=1_000_000, line
    math_rows[name] = dict(inputs=int(count),platform_differences=int(platform_differences),platform_max_ulp=int(max_ulp))
assert sorted(math_rows)==['ceil','floor','fmod','trunc'], math
# R11: a seeded generator compares every K entry point with Rust on a
# million admitted plans and a million byte strings, in one process.
generated = run(work/'plans','--generated',cwd=tree,log='generated').strip().splitlines()[-1]
match = re.fullmatch(r'(\d+) plans, (\d+) byte strings, (\d+) invalid',generated)
assert match and int(match[1])>=1_000_000 and int(match[2])>=1_000_000, generated
generated = dict(plans=int(match[1]),byte_strings=int(match[2]),invalid_utf8=int(match[3]),seed='0x9e3779b97f4a7c15')
tests = suite(raw)
(work/'parity.lsrk').write_text(source+tests)
result = run(laser,'test','parity.lsrk',log='parity')
print(result[-240:],flush=True)
count = tests.count('pub fn test_')
assert f'{count}/{count} passed' in result
targeted = boundaries(work/'boundaries')
commands.append('python3 -B term/oracle/boundaries.py $K_WORK/boundaries')
# Mutations run after Rung 3 is installed, so survivors of the K-only
# replay are retried against the unchanged Rust tests through the adapter.
repo = prepare(tree,work)
# TERM_MUTATE names the K files edited since the committed evidence; only
# those are swept again. The other files keep their committed counts,
# recorded separately with the joined source hash they were swept at.
swept = env.get('TERM_MUTATE','').split() or parts
assert set(swept) <= set(parts), swept
rows = mutations(work/'mutations',repo,swept)
previous = json.loads((src/'evidence.json').read_text())
carried = {f:c for f,c in {**previous['rung2']['mutations'],**previous['rung2'].get('mutations_carried',{})}.items() if f not in swept}
assert set(rows)|set(carried) == set(parts), sorted(set(parts)-set(rows)-set(carried))
carried_hash = previous['rung2'].get('mutations_carried_sha256') or previous['rung1']['sha256']
env['TMPDIR'] = str(work)
commands.append('python3 -B term/oracle/mutate.py $K_WORK/mutations '+' '.join(swept)+' (kmutate --max 40 --jobs 3 --seed 1254 per file; survivors rerun under cargo test -p contract-lower)')
ev['rung2'] = dict(commands=commands[:],targeted_refusals=targeted,generated=generated,libm=math_rows,
                   generated_sample=len(sample.splitlines()),limits=len(limits.splitlines()),plans=len(raw.splitlines()),
                   sites_per_native_and_wasm=sites,wasm_capacity_refusals_retried=retried,three_arm_tests=count,
                   three_arm_plans=count-len(limits.splitlines())-(oracle/'private.lsrk').read_text().count('pub fn test_'),
                   mutations=rows,seeded=sum(sum(c.values()) for c in rows.values()),
                   refused=sum(v for c in rows.values() for k,v in c.items() if k not in ('SURVIVED','equivalent')),
                   equivalent=sum(c.get('equivalent',0) for c in rows.values()),
                   **(dict(mutations_carried=carried,mutations_carried_sha256=carried_hash) if carried else {}))
commands.clear()
commands.append('python3 -B term/oracle/integrate.py $K_WORK')
env['EXACT_ROOT'] = str(repo)
ev['integration_root'] = '$K_WORK/integrated'
def cargo(label,name,*options, ignored=False):
    marker = work/(label+'.trace')
    marker.unlink(missing_ok=True)
    calls = work/(label+'.calls')
    calls.unlink(missing_ok=True)
    env['TERM_TRACE']=str(marker)
    env['TERM_CALLS']=str(calls)
    output=run('cargo','test','--offline','--locked','-p',name,*options,'--no-fail-fast','--',
               *(['--ignored','--test-threads=1'] if ignored else ['--test-threads=2']),cwd=repo,log=label)
    counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',output)
    assert counts and sum(int(p) for p,i in counts)>0
    if label in ('lower','cli','cli_lib','surface'):
        assert marker.exists()
    called = sorted(set(calls.read_text().split())) if calls.exists() else []
    return dict(passed=sum(int(p) for p,i in counts),ignored=sum(int(i) for p,i in counts),invoked_pass=marker.exists(),
                k_entries=called)

ev['rung3'] = dict(commands=commands,lower=cargo('lower','contract-lower'),
    wide=cargo('wide','contract-lower','--test','operand_limits',ignored=True),
    dependent=cargo('origin','exact-engine-origin'),
    cli_library=cargo('cli_lib','contract','--lib'),
    cli_termination=cargo('cli','contract','--test','termination_coverage'))
# Keep the extra test separate from the original Cargo suites and counts.
# It compares the public Check queries with Rust's recorded answers.
cases = install(oracle,repo,raw)
commands.append('copy term/oracle/adapter_surface.rs, cases.rs and the case lines of plans.txt to $K_WORK/integrated/contract/lower/tests/')
ev['rung3']['supplemental'] = cargo('surface','contract-lower','--test','term_adapter_surface')
ev['rung3']['supplemental']['cases'] = cases
# R9: every K entry the adapter names ran during the Cargo suites, and
# each seeded adapter skip makes a test fail.
reached = sorted({name for row in ev['rung3'].values() if isinstance(row,dict) for name in row['k_entries']})
assert reached==entries(), f'K entries never called: {sorted(set(entries())-set(reached))}'
ev['rung3']['k_entries_reached'] = len(reached)
env.pop('TERM_CALLS')
ev['rung3']['skip_faults'] = skip_faults(repo,work)
commands.append('python3 -B term/oracle/adapter_checks.py (each skip seeded in $K_WORK/integrated, cargo test must fail)')
assert hashlib.sha256(Path(laser).read_bytes()).hexdigest()==ev['compiler_sha256'], 'compiler changed during check'
print(ev['rung3'])
(work/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
