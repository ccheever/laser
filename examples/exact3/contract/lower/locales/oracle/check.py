"""A clean scratch build, oracle regeneration and three-arm replay."""
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from join import library, src
from probe import replay
from subset import subset

oracle = src/'oracle'
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='locales.',dir=target))
print(work,flush=True)
env['TMPDIR']=str(work)
laser=env['LASER']
compiler_hash=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
mode=sys.argv[1:] or ['check']
assert mode in (['check'],['bench'],['harvest'],['replay'],['differential'])
def run(*args, cwd=work, log='command', refuse=False, extra=None):
    p=subprocess.run(args,cwd=cwd,env=extra,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if (p.returncode!=0)!=refuse or (refuse and 'FAIL test_cl_' not in p.stdout):
        print(p.stdout[-3000:])
        sys.exit(f'{log} unexpected return {p.returncode}')
    return p.stdout

def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()

reference=tree/'contract/lower/src'
cargo=['cargo','build','--offline','--locked','--release','-p','contract-lower','-p','contract-syntax','-p','exact-kernel-style','-p','exact-plan','-p','contract-types']
def driver(name,fixture=None):
    deps=[]
    for d in [target/'release/deps',*target.glob('release/build/*/*/out')]:
        if d.is_dir(): deps+=['-L',f'dependency={d}']
    for lib in ['contract_lower','contract_syntax','exact_kernel_style','contract_types','exact_plan']:
        deps+=['--extern',f'{lib}={target}/release/lib{lib}.rlib']
    icu=next(target.glob('release/build/icu_locale/*/out/libicu_locale-*.rlib'))
    deps+=['--extern',f'icu_locale={icu}']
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
if mode!=['replay']:
    run(*cargo,cwd=tree,log='reference')
    for f in ['error','intersect','live_time','frames','media','formats','strings']:
        shutil.copy(reference/(f+'.rs'),work)
    if mode!=['bench']:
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
            vectors.write_text(raw)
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
run('rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi','abi/locales.rs','-O','-L',work,'-l','static=locales','-o','libcl_ffi.rlib',log='bindings')
if mode==['bench']:
    driver('bench')
    print(run('/usr/bin/time','-f','peak_rss_kib=%M','./bench',log='bench'))
    sys.exit(0)
probe=replay(work,driver,run,vectors)
driver('all')
rtl=int(run('./all','--rtl',log='directions'))
print('Native ICU comparisons',rtl,flush=True)
tags=sorted(json.loads((reference.parent/'cldr/formats.json').read_text())['locales'])
p=subprocess.run([work/'all'],cwd=work,input='\n'.join(tags)+'\n',text=True,stdout=subprocess.PIPE,check=True)
(work/'formats.tsv').write_text(p.stdout)
assert len(p.stdout.splitlines())==len(tags)
print('All CLDR records and short buffers',len(tags),flush=True)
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
    ('rtl','if lang==0x756e64:', 'if lang!=0x756e64:'),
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
pins={}
for key,f in [('exact3','exact3-pin'),('laser','compiler-pin')]:
    pin=Path(env.get('KPORT',''))/f
    pins[key]=pin.read_text().strip() if pin.exists() else run('git','rev-parse','HEAD',cwd=tree if key=='exact3' else Path(laser).resolve().parent).strip()
assert compiler_hash==hashlib.sha256(Path(laser).read_bytes()).hexdigest(), 'compiler changed during check'
ev=dict(
    pins=pins, host=platform.platform(), rust=run('rustc','--version').strip(),
    compiler_sha256=compiler_hash, source_sha256=sha(source), vectors_sha256=sha(raw),
    rung1=dict(
        commands=['laser verify locales.lsrk --lean',
                  'laser build locales.lsrk --release --lean --static-lib liblocales.a --emit-abi abi',
                  'rustc --edition=2024 --crate-type=rlib --crate-name cl_ffi abi/locales.rs -O -L . -l static=locales -o libcl_ffi.rlib'],
        approved=approved, residual=total-approved),
    rung2=dict(
        commands=[' '.join(cargo), 'rustc -O vectors.rs (dependencies in check.py)', './vectors',
                  'rustc -O --cfg adapter probe/lib.rs (dependencies in check.py)', './probe-driver',
                  'rustc -O all.rs (dependencies in check.py)', './all --rtl', './all < CLDR locale list',
                  'laser test parity.lsrk', 'laser test faultN.lsrk',
                  'laser build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_test_cl_*',
                  'node oracle/wasm.js '+str(n)],
        adapter_replay=probe, tests=n, wasm_tests=n, icu_native=rtl,
        all_cldr_native=len(tags), cldr_short_buffers=len(tags),
        vectors={k:len(v) for k,v in cases.items()}, mutations_refused=len(mutations)))
if mode==['check']:
    print('Running unmodified crate and dependent suites',flush=True)
    print(run(sys.executable,'-B',oracle/'adapter/run.py',log='adapter'),flush=True)
    ev['rung3']=dict(commands=['python3 -B oracle/adapter/run.py'],ORIGIN_MODEL_SEED=1245,
                     suites=json.loads((work/'integration.json').read_text()))
assert source==library() and raw==vectors.read_text(), 'inputs changed during check'
(src/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
