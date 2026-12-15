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
def run(label,*args,cwd=None,fail=False):
    commands.append(' '.join(str(x).replace(str(src),'.').replace(laser,'laser') for x in args))
    p=subprocess.run(args,cwd=cwd or work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(label+'.log')).write_text(p.stdout)
    if bool(p.returncode)!=fail: sys.exit(label+' failed\n'+p.stdout[-3000:])
    return p.stdout
def digest(b): return hashlib.sha256(b).hexdigest()
def harvest():
    ref=(root/'contract/lower/src/grouped.rs').read_text()
    original=re.search(r"pub\(crate\) fn accessory\(.*?\n}",ref,re.S).group()
    (work/'accessory.rs').write_text(original+'\n'+(here/'accessory.rs').read_text())
    run('compile','rustc','--edition=2024','accessory.rs','-o','accessory')
    return run('live','./accessory')
def assemble():
    body='\n'.join((src/p).read_text() for p in (src/'sources.txt').read_text().splitlines())
    shutil.copyfile(lead/'types.lsrk',work/'types.lsrk')
    return import_records(library()+'\n'+body)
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
    vectors.write_text(harvest())
    sys.exit()
data=vectors.read_text()
source=assemble()
tests,counts=replay(data)
import vectors as v
rows=(here/'cases.tsv').read_text()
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
verify=run('verify',laser,'verify','groups.lsrk','--lean')
approved,sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
run('build',laser,'build','groups.lsrk','--release','--lean','--static-lib','libgroups.a','--emit-abi','abi')
if mode==['bench']:
    import resource,statistics
    harvest()
    rust=(work/'accessory.rs').read_text().split('fn main()')[0]
    (work/'bench.rs').write_text(rust+(here/'bench.rs').read_text())
    run('opt','rustc','--edition=2024','-O','bench.rs','-L.','-lstatic=groups','-o','bench')
    raw=run('timings','./bench')
    pairs=[list(map(int,line.split())) for line in raw.splitlines()]
    ratio=[k/r for r,k,n in pairs]
    print("accessory 700000 calls, ns: Rust K Rust",raw,sep='\n')
    print("K/Rust (min, median, max)",min(ratio),statistics.median(ratio),max(ratio))
    print("Rust control",statistics.median(n/r for r,k,n in pairs))
    sys.exit()
suite=source+tests.replace('pub fn test_cl_groups_', '@export_abi\npub fn test_cl_groups_')
(work/'suite.lsrk').write_text(suite)
names=re.findall(r'^pub fn (test_cl_groups_\w+)\(',suite,re.M)
assert len(names)==passed
run('wasm',laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*[a for n in names for a in ('--wasm-export','laser_'+n)])
print(run('wasm_test','node',here/'wasm.js',str(total)),flush=True)
assert harvest()==data,'Rust answers changed'
control=integrated=None
if mode!=['slice']:
    import runtime
    control,live=runtime.harvest(run)
    if rows!=live:
        (work/'changed.tsv').write_text(live)
        sys.exit("Rust answers changed, compare changed.tsv")
    integrated=runtime.integrate(run)
(work/'fault.lsrk').write_text(source.replace('b"chevron.right"','b"chevron.left"')+tests)
assert 'FAIL test_cl_groups_accessory_' in run('fault',laser,'test','fault.lsrk','--pilot-fuel','200000000',fail=True)
report=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],host=platform.platform(),rustc=run('version','rustc','--version').strip(),
            source=digest(source.encode()),vectors=digest((data+rows).encode()),commands=commands,
            compiler_sha256=digest(Path(laser).read_bytes()),control=control,rung3=integrated,
            rung1=dict(approved=approved,residual=sites-approved),rung2=dict(parity=passed,wasm=passed,vectors=counts,mutations=1))
(src/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['rung1'],report['rung2'],report['rung3'])
