from pathlib import Path
import os,re,sys,json,platform,subprocess,shutil,hashlib,collections
from tree import work,root,overlay,stage
if not __debug__: sys.exit("Enable assertions")
here=Path(__file__).resolve().parent
src=here.parent
lead=Path(os.environ.get('CG_LEAD',src.parent))
sys.path.insert(0,str(lead/'oracle'))
from join import library,import_records
env=os.environ
laser=env['LASER']
commands=[]
from tool_identity import identity,require_unchanged
initial=identity()
def run(label,*args,cwd=None,fail=False):
    commands.append(' '.join(str(x).replace(str(src),'.').replace(laser,'laser') for x in args))
    p=subprocess.run(args,cwd=cwd or work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(label+'.log')).write_text(p.stdout)
    if bool(p.returncode)!=fail: sys.exit(label+' failed (exit %s)\n'%p.returncode+p.stdout[-3000:])
    return p.stdout
def digest(b): return hashlib.sha256(b).hexdigest()
def harvest():
    ref=(root/'contract/lower/src/grouped.rs').read_text()
    original=re.search(r"pub\(crate\) fn accessory\(.*?\n}",ref,re.S).group()
    (work/'accessory.rs').write_text(original+'\n'+(here/'accessory.rs').read_text())
    run('compile','rustc','--edition=2024','accessory.rs','-o','accessory')
    return run('live','./accessory')
def assemble():
    import assemble as joiner
    shutil.copyfile(lead/'types.lsrk',work/'types.lsrk')
    return joiner.assemble(src,lead)
def replay(data):
    cases=collections.defaultdict(list)
    for line in data.splitlines():
        name,expr=line.split(' ',1)
        cases[name].append(expr)
    code=''
    for name,exprs in cases.items():
        for i in range(0,len(exprs),10):
            code+=f'\npub fn test_cl_groups_{name}_{i}() -> bool:\n  facets no_gc, fuel\n'
            for expr in exprs[i:i+10]:code+='  if not ('+expr+'): return false\n'
            code+='  return true\n'
    return code,{k:len(v) for k,v in cases.items()}
mode=sys.argv[1:]

if mode==['probe']:
    work=Path(os.environ['TMPDIR']).resolve()/'trial'
    work.mkdir(exist_ok=True,parents=True)
vectors=here/'vectors.txt'
if mode==['harvest']:
    (work/'vectors.txt').write_text(harvest())
    sys.exit()
data=vectors.read_text()
from provenance import sources,coverage
if mode!=['probe']: provenance=sources(src,lead)
source=assemble()
tests,counts=replay(data)
import vectors as v
control=integrated=semantic=None
if mode!=['probe']:
    (work/'groups.lsrk').write_text(source)
    verify=run('verify',laser,'verify','groups.lsrk','--lean')
    approved,sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    run('build',laser,'build','groups.lsrk','--release','--lean','--static-lib','libgroups.a','--emit-abi','abi')
if mode==['refresh']:
    import runtime
    control,live=runtime.harvest(run)
    semantic,live_plans=runtime.differential(run)
    (work/'cases.tsv').write_text(live)
    (work/'plans.tsv').write_text(live_plans)
    print('Candidate vectors written under CARGO_TARGET_DIR/lower_groups')
    sys.exit()
plans=(here/'plans.tsv').read_text()
reference=(here/'cases.tsv').read_text()
rows=reference+plans
more,observed=v.replay(rows)
tests+=more
counts.update(observed)
(work/'groups.lsrk').write_text(source)
(work/'parity.lsrk').write_text(source+tests)
parity=run('parity',laser,'test','parity.lsrk','--pilot-fuel','200000000')
print(parity,flush=True)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',parity).groups())
assert passed==total>0 and '3-arm parity' in parity
if mode==['probe']:sys.exit()
if mode==['bench']:
    import statistics
    harvest()
    rust=(work/'accessory.rs').read_text().split('fn main()')[0]
    (work/'bench.rs').write_text(rust+(here/'bench.rs').read_text())
    run('opt','rustc','--edition=2024','-O','bench.rs','-L.','-lstatic=groups','-o','bench')
    # Measure the benchmark child only, excluding compiler and linker peaks.
    commands.append('./bench')
    child=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    raw=child.stdout.read()
    _,status,usage=os.wait4(child.pid,0)
    child.returncode=os.waitstatus_to_exitcode(status)
    assert child.returncode==0
    (work/'timings.log').write_text(raw)
    rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    print(run('laser_version',laser,'--version').strip())
    print(run('version','rustc','--version').strip())
    print('benchmark peak RSS (bytes)',rss)
    pairs=[list(map(int,line.split())) for line in raw.splitlines()]
    ratio=[k/r for r,k,n in pairs]
    print("accessory 700000 calls, ns: Rust K Rust",raw,sep='\n')
    print("K/Rust (min, median, max)",min(ratio),statistics.median(ratio),max(ratio))
    print("Rust control",statistics.median(n/r for r,k,n in pairs))
    sys.exit()
suite=re.sub(r'^(?:pub )?fn (test_\w+)\(',r'@export_abi\npub fn \1(',source+tests,flags=re.M)
(work/'suite.lsrk').write_text(suite)
names=re.findall(r'^pub fn (test_\w+)\(',suite,re.M)
assert len(names)==passed
run('wasm',laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*[a for n in names for a in ('--wasm-export','laser_'+n)])
print(run('wasm_test','node',here/'wasm.js',str(total)),flush=True)
if mode==['k']:
    print('K-only source',digest(source.encode()),'Lean',approved,'of',sites,flush=True)
    sys.exit()
assert harvest()==data,'Rust answers changed'
shutil.copyfile(here/'abi.rs',work/'abi.rs')
(work/'all.tsv').write_text(rows)
run('ffi_build','rustc','--edition=2024','abi.rs','-L.','-lstatic=groups','-o','ffi_test')
abi=run('ffi','./ffi_test','all.tsv').strip()
print(abi,flush=True)
import fault
(work/'fault.lsrk').write_text(fault.poison(source)+tests)
mutations=fault.refusals(run('fault',laser,'test','fault.lsrk','--pilot-fuel','200000000',fail=True),observed)
print(mutations,'poisoned results refused',flush=True)
if mode not in (['slice'],['refresh']):
    import runtime
    control,live=runtime.harvest(run)
    if reference!=live:
        (work/'changed.tsv').write_text(live)
        sys.exit("Rust answers changed, compare changed.tsv")
    semantic,live_plans=runtime.differential(run)
    if plans!=live_plans:
        (work/'updated_plans.tsv').write_text(live_plans)
        sys.exit("K edits changed, compare updated_plans.tsv")
if mode!=["slice"]:
    discarded=runtime.discard_probe(run)
    from generated import compare
    generated=compare(run)
    integrated=runtime.integrate(run)
    assert integrated['exact-core-eval']['hits']
else:
    sys.exit()
version=run('laser_version',laser,'--version').strip()
pin=re.search(r'git=([a-f0-9]{40})',version).group(1)
assert pin==env['K_PIN']
rust_version=run('version','rustc','--version').strip()
assert rust_version.split()[1]==env['RUSTUP_TOOLCHAIN'].split('-')[0]
require_unchanged(initial,'group replay')
report=dict(installed_entries=json.loads((work/'entries.json').read_text()),checker_sha256=initial['checker_sha256'],exact3=env['EXACT3_PIN'],compiler=pin,compiler_version=version,host=platform.platform(),rustc=rust_version,
            source=digest(source.encode()),vectors=digest((data+rows).encode()),commands=commands,
            provenance=provenance,coverage=coverage(src,root,lead),
            types_sha256=digest((work/'types.lsrk').read_bytes()),
            compiler_sha256=digest(Path(shutil.which(laser)).read_bytes()),control=control,rung3=integrated,
            rung1=dict(approved=approved,residual=sites-approved),rung2=dict(discarded=discarded,generated=generated,parity=passed,wasm=passed,vectors=counts,mutations=mutations,abi=abi,semantic=semantic))
(work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['rung1'],report['rung2'],report['rung3'])
