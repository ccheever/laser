"""A clean scratch build, oracle regeneration and three-arm replay."""
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from join import library, lower, src
from probe import replay
from compare import compare
from subset import subset

oracle = src/'oracle'
env = os.environ
tree = Path(env['RUST_TREE']).resolve() if 'RUST_TREE' in env else None
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
env['CARGO_TARGET_DIR']=str(target)
if tree is not None: env['RUST_TREE']=str(tree)
for tool in ['LASER','LASER_LEAN_CHECK']:
    env[tool]=str(Path(shutil.which(env[tool]) or env[tool]).resolve())
env['LASER_CACHE_DIR']=str(Path(env['LASER_CACHE_DIR']).resolve())
env.pop('CL_CALLS',None)
env.pop('CL_SKIP',None)
env.pop('CL_LOCALES_TRACE',None)
work = Path(tempfile.mkdtemp(prefix='locales.',dir=target))
print(work,flush=True)
env['TMPDIR']=str(work)

# The group uses the lead's base exactly once, also in staged checkouts.
def audit_base():
    snapshots = lower.parents[1]/'base/snapshot'
    versions = sorted(snapshots.glob('[0-9][0-9][0-9]'), reverse=True)
    root = lower/'vendor/base'
    matches = {}
    for path in sorted(root.rglob('*.lsrk')):
        module = path.relative_to(root)
        data = path.read_bytes()
        match = next((v.name for v in versions if (v/module).is_file()
                      and (v/module).read_bytes() == data), None)
        print('base', match or 'unpublished', module, flush=True)
        matches[module.as_posix()] = match
    if not versions or not matches or set(matches.values()) != {versions[0].name}:
        sys.exit('missing, stale or unpublished shared base files')
    return matches

base = audit_base()
laser=env['LASER']
compiler_hash=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
mode=sys.argv[1:] or ['check']
assert mode in (['check'],['bench'],['harvest'],['replay'],['differential'],['k-only'])
def run(*args, cwd=work, log='command', refuse=False, extra=None):
    p=subprocess.run(args,cwd=cwd,env=extra,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if (p.returncode!=0)!=refuse or (refuse and 'FAIL test_cl_' not in p.stdout):
        print(p.stdout[-3000:])
        sys.exit(f'{log} unexpected return {p.returncode}')
    return p.stdout

def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()

reference=tree/'contract/lower/src' if tree else None
cargo=['cargo','build','--offline','--locked','--release','--message-format=json','-p','contract-lower','-p','contract-syntax','-p','exact-kernel-style','-p','exact-plan','-p','contract-types']
def rust_libraries():
    messages=run(*cargo,cwd=tree,log='reference')
    paths=set()
    libs={}
    for line in messages.splitlines():
        if not line.startswith('{'): continue
        row=json.loads(line)
        if row.get('reason')!='compiler-artifact': continue
        for filename in row['filenames']:
            path=Path(filename)
            paths.add(path.parent)
            if path.suffix=='.rlib': libs[row['target']['name']]=path
    flags=[]
    for path in sorted(paths): flags+=['-L',f'dependency={path}']
    for lib in ['contract_lower','contract_syntax','exact_kernel_style','contract_types','exact_plan','icu_locale']:
        flags+=['--extern',f'{lib}={libs[lib]}']
    return flags

def driver(name,fixture=None):
    deps=rust_flags.copy()
    if (work/'libcl_ffi.rlib').exists():
        deps+=['-L',work,'--extern',f'cl_ffi={work}/libcl_ffi.rlib']
    if fixture:
        args=['--cfg','adapter',fixture]
        output='probe-driver'
    else:
        shutil.copy(oracle/(name+'.rs'),work)
        args=[work/(name+'.rs')]
        output=name
    run('rustc','--edition=2024','-O','-C','panic=abort',*args,*deps,'-o',work/output,log=name+'_compile')
vectors=oracle/'vectors.tsv'
if mode not in (['replay'],['k-only']):
    rust_flags=rust_libraries()
    for f in ['error','intersect','live_time','frames','media','formats','strings']:
        shutil.copy(reference/(f+'.rs'),work)
    if mode!=['bench']:
        shutil.copy(oracle/'generated.rs',work)
        shutil.copy(oracle/'string_cases.rs',work)
        shutil.copy(oracle/'media_cases.rs',work)
        shutil.copy(oracle/'format_cases.rs',work)
        shutil.copy(reference.parent/'tests/attr_cuts.rs',work)
        numeric=(reference/'values.rs').read_text().split('pub(crate) fn numeric_literal',1)[1].split('\n}',1)[0]
        (work/'values.rs').write_text('use contract_syntax::{Expr,UnOp};\npub(crate) fn numeric_literal'+numeric+'\n}')
        (work/'projection.rs').write_text((oracle/'adapter/projection.rs').read_text().split('pub fn result(')[0])
        driver('vectors')
        raw=run('./vectors',log='vectors')
        if mode==['harvest']:
            (work/'vectors.tsv').write_text(raw)
            sys.exit(0)
        if raw!=vectors.read_text(): sys.exit('vector drift, inspect vectors.log')

source=library()
cases=collections.defaultdict(list)
for row in vectors.read_text().splitlines():
    name,expr=row.split('\t')
    cases[name].append(expr)
def tests(groups):
    body=(oracle/'replay.lsrk').read_text()
    for name in groups:
        rows=cases[name]
        batch=1 if name in ("record","records","push") else 10
        for i in range(0,len(rows),batch):
            body+=f'\npub fn test_cl_locales_{name}_{i}() -> bool:\n  facets no_gc, fuel\n'
            for expr in rows[i:i+batch]:
                body+='  if not ('+expr+'): return false\n'
            body+='  return true\n'
    return body

def parity(code,name='parity',refuse=False):
    (work/(name+'.lsrk')).write_text(code)
    return run(laser,'test',name+'.lsrk',log=name,refuse=refuse)

if mode==['replay']:
    print(parity(source+tests(cases)))
    sys.exit(0)

(work/'locales.lsrk').write_text(source)
verify=run(laser,'verify','locales.lsrk','--lean',log='verify')
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
print('Lean',approved,total,flush=True)
run(laser,'build','locales.lsrk','--release','--lean','--static-lib','liblocales.a','--emit-abi','abi',log='native')
if mode==['k-only']:
    print(parity(source+tests(cases)))
    run(laser,'build','locales.lsrk','--target=wasm32','--release','--lean',log='wasm_native')
    sys.exit(0)
run('rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi','abi/locales.rs','-O','-L',work,'-l','static=locales','-o','libcl_ffi.rlib',log='bindings')
if mode==['bench']:
    driver('bench')
    print(run(sys.executable,'-B',oracle/'measure.py','./bench',log='bench'))
    sys.exit(0)
probe=replay(work,driver,run,vectors)
run('rustc','--edition=2024','-O',oracle/'debug.rs','-o','debug',log='unicode_compile')
rom,scalars=run('./debug',log='unicode').splitlines()
assert rom+'\n'==(src/'unicode.lsrk').read_text(), 'pinned Unicode escape table drift'
print('Unicode scalars',scalars,flush=True)
driver('all')
projection_cases=int(run('./all','--projection',log='projection'))
print('Projection inputs',projection_cases,flush=True)
rtl=int(run('./all','--rtl',log='directions'))
print('Native ICU comparisons',rtl,flush=True)
tags=sorted(json.loads((reference.parent/'cldr/formats.json').read_text())['locales'])
p=subprocess.run([work/'all'],cwd=work,input='\n'.join(tags)+'\n',text=True,stdout=subprocess.PIPE,check=True)
(work/'formats.tsv').write_text(p.stdout)
assert len(p.stdout.splitlines())==len(tags)
print('All CLDR records and short buffers',len(tags),flush=True)
generated=compare(work)
assert set(generated['entries'])==set(probe['omissions_refused'])
suite=source+tests(cases)
log=parity(suite)
print(log[-300:],flush=True)
passed,n=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
assert passed==n>0 and '3-arm parity' in log
(work/'suite.lsrk').write_text(suite.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
names=re.findall(r'^pub fn (test_cl_\w+)\(',suite,re.M)
assert len(names)==n
run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
    *[x for name in names for x in ('--wasm-export','laser_'+name)],log='wasm')
print(run('node',oracle/'wasm.js',str(n),log='wasm_run'),flush=True)
mutations=[
    ('text','if op==6 and not is_string:', 'if op==6 and is_string:'),
    ('bake','if not locale: flags+=1','if locale: flags+=1'),
    ('texts','indices[n]=index','indices[n]=index+1'),
    ('push','if n==0: return 3','if n==0: return 4'),
    ('rtl','if n==1 or ext==0 or ext==116','if n!=1 or ext==0 or ext==116'),
    ('rtl','if lang==0x756e64:', 'if lang!=0x756e64:'),
    ('rtl','ext==117 and n==2 and tag[start+1]<65', 'ext==117 and n==2 and tag[start+1]<=65'),
    ('rtl','n==2 and tag[start]>=65', 'n==2 and tag[start]>65'),
    ('record','dst[p]=29','dst[p]=31'),
    ('record','if order==0: return CL_LOCALES_INDEX','if order==1: return CL_LOCALES_INDEX'),
    ('records','if different: return p','if not different: return p'),
    ('literal','n<=4.0','n<4.0'),
    ('audio','if kind!=3: rows[p]', 'if kind==3: rows[p]'),
    ('session','if action==0 or claims:', 'if action==0 and claims:'),
    ('metadata','244+i','245+i'),
    ('frame','if sandbox!=0:', 'if sandbox==0:'),
    ('cmd','if state!=2:', 'if state==2:'),
    ('web','src.len>7 and','src.len>=7 and'),
    ('time','hi<=lo','hi<lo'),
    ('time','if time and not instant:', 'if time and instant:'),
    ('css','if s[i]!=101:', 'if s[i]!=69:'),
           ('margin','if count==4: return 1','if count==5: return 1'),
           ('margin','(bits[0]&0x7ff0000000000000)!=','(bits[0]&0x7ff0000000000000)==')]
for i,(group,old,new) in enumerate(mutations):
    assert source.count(old)==1,old
    code=source.replace(old,new)+tests([group])
    code=re.sub(r'pub fn test_cl_locales_(?!'+group+r'_\d)', 'fn cl_omit_',code)
    small=subset(code).replace('@export_abi\n','')
    assert 'pub fn test_cl_' in small
    parity(small,'fault'+str(i),True)
pins=dict(exact3=env.get('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=tree).strip(),
          laser=env.get('K_PIN') or env['LASER_PIN'])
assert compiler_hash==hashlib.sha256(Path(laser).read_bytes()).hexdigest(), 'compiler changed during check'
ev=dict(
    pins=pins, base=base, host=platform.platform(), rust=run('rustc','--version').strip(),
    compiler_sha256=compiler_hash, source_sha256=sha(source), vectors_sha256=sha(raw),
    rung1=dict(
        commands=['laser verify locales.lsrk --lean',
                  'laser build locales.lsrk --release --lean --static-lib liblocales.a --emit-abi abi',
                  'rustc --edition=2024 --crate-type=rlib --crate-name cl_ffi abi/locales.rs -O -L . -l static=locales -o libcl_ffi.rlib'],
        approved=approved, residual=total-approved),
    rung2=dict(
        commands=[' '.join(cargo), 'rustc -O vectors.rs (dependencies in check.py)', './vectors',
                  'rustc -O --cfg adapter probe/lib.rs (dependencies in check.py)', './probe-driver',
                  './probe-driver (CL_SKIP per entry)', 'rustc --edition=2024 -O oracle/debug.rs -o debug','./debug',
                  './vectors GROUP COUNT SEED | ./probe-driver GROUP COUNT SEED (locale, policy, formats)',
                  './all --projection','rustc -O all.rs (dependencies in check.py)', './all --rtl', './all < CLDR locale list',
                  'laser test parity.lsrk', 'laser test faultN.lsrk',
                  'laser build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_test_cl_*',
                  'node oracle/wasm.js '+str(n)],
        adapter_replay=probe, unicode_scalars=int(scalars), projection_cases=projection_cases,
        generated=generated, tests=n, wasm_tests=n, icu_native=rtl,
        all_cldr_native=len(tags), cldr_short_buffers=len(tags),
        vectors={k:len(v) for k,v in cases.items()}, mutations_refused=len(mutations)))
if mode==['check']:
    print('Running unmodified crate and dependent suites',flush=True)
    print(run(sys.executable,'-B',oracle/'adapter/run.py',log='adapter'),flush=True)
    suites=json.loads((work/'integration.json').read_text())
    reached=set(suites['lower']['modules']) | set(suites['dependent']['modules'])
    assert reached==set(probe['modules']), 'missing default Rust suite calls'
    ev['rung3']=dict(commands=['python3 -B oracle/adapter/run.py'],ORIGIN_MODEL_SEED=1245,
                     suites=suites)
assert compiler_hash==hashlib.sha256(Path(laser).read_bytes()).hexdigest(), 'compiler changed during integration'
assert source==library() and raw==vectors.read_text(), 'inputs changed during check'
report=work/'evidence.json'
report.write_text(json.dumps(ev,indent=2)+'\n')
# The aggregate checks a fresh copy without the group evidence file.
if not (src/'evidence.json').exists():
    shutil.copyfile(report,src/'evidence.json')
print('Evidence',report)
