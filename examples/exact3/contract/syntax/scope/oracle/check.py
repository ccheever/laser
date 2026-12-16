"""Fresh isolated run. Build mode has no dependency on the Rust checkout."""
import filecmp, hashlib, json, os, platform, re, shutil, subprocess as sp, sys, tempfile
from pathlib import Path
from join import join
from replay import tests,edges

src=Path.cwd()
oracle=src/'oracle'
env=os.environ
target=Path(env['CARGO_TARGET_DIR']).resolve()
work=Path(tempfile.mkdtemp(prefix="scope.",dir=target))
print(work,flush=True)
os.chdir(work)
laser=env['LASER']
mode=sys.argv[1:] or ['all']
assert mode in (['all'],['build'],['bench'])
bench=mode==['bench']
ev=dict(host=platform.platform(),commands={})
stage="identity"
def run(*a,cwd=work,extra=None,name=None):
    a=list(map(str,a))
    cmd=' '.join(a).replace(str(work),'$work').replace(str(src),'$group').replace(str(target),'$CARGO_TARGET_DIR').replace(laser,'$LASER')
    cmd=cmd.replace(str(src.parents[2]),'$EXACT3_K').replace(str(target.resolve()),'$CARGO_TARGET_DIR').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    ev['commands'].setdefault(stage,[]).append(cmd)
    print(stage,cmd[:110],flush=True)
    p=sp.run(a,cwd=cwd,stdout=sp.PIPE,stderr=sp.STDOUT,text=True,env={**env,**(extra or {})})
    if name:Path(name).write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-5000:]);p.check_returncode()
    return p.stdout
def cargo(*args,cwd,extra=None,name=None):
    return run("cargo",args[0],"--offline","--locked",*args[1:],cwd=cwd,extra=extra,name=name)
def artifacts(log):
    return [json.loads(l) for l in log.splitlines() if l.startswith('{"reason":')]
def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def compare(a,b):
    if not filecmp.cmp(a,b,shallow=False):
        with open(a,'rb') as left,open(b,'rb') as right:
            for i,(l,r) in enumerate(zip(left,right)):
                if l!=r:
                    at=next((k for k,(x,y) in enumerate(zip(l,r)) if x!=y),min(len(l),len(r)))
                    print('first difference',i+1,at,l[:200],l[max(0,at-45):at+80],r[max(0,at-45):at+80])
                    break
        raise AssertionError((a,b))
def report():
    doc=json.dumps(ev,indent=2)+'\n'
    Path("evidence.json").write_text(doc)
    print(work/'evidence.json',flush=True)
# This contract is independent of the implementation being checked.
required=frozenset("""
cs_scope_page cs_scope_what cs_scope_elsewhere cs_scope_foreign_shape cs_rescope
cs_scope_collect cs_summary cs_resolve_clock_timelines cs_implicit_notfound
cs_implicit_notfound_view cs_notfound_reply
""".split())
def entries(text):
    found=set(re.findall(r'scope_ffi::(cs_\w+)\s*\(',text))
    if found!=required:
        raise ValueError(f'adapter entry mismatch: missing {sorted(required-found)}, unexpected {sorted(found-required)}')
    return found
def binding(negative):
    content=Path('abi/scope.rs').read_text()
    adapter='\n'.join(p.read_text() for p in (oracle/'adapter').glob('*.rs'))
    names=entries(adapter)
    if negative:
        # Reproduce the reviewer's exact source replacement as well as
        # deleting each call independently below.
        stock=(root/'contract/syntax/src/scope.rs').read_text()
        body=re.search(r'(?ms)^impl Kind \{.*?^\}',stock).group()
        swapped,n=re.subn(r'(?ms)^impl Kind \{.*?^\}',lambda _:body,adapter)
        assert n==1
        try:entries(swapped)
        except ValueError as e:
            assert 'cs_scope_what' in str(e)
            ev['rust_replacement_refused']='Kind::what'
        else:raise AssertionError('stock Kind::what was accepted')
        ev['removed_calls']=[]
        for fn in sorted(required):
            # Simulate keeping a Rust answer while removing the K call.
            try:entries(adapter.replace('scope_ffi::'+fn+'(', 'rust_answer('))
            except ValueError:ev['removed_calls'].append(fn)
            else:raise AssertionError(fn)
    for fn in sorted(names):
        head=re.search(rf'pub fn {fn}\(.*?\{{',content).group()
        if negative:
            missing=fn in ('cs_scope_page','cs_scope_foreign_shape','cs_scope_elsewhere','cs_notfound_reply')
            value='u32::MAX' if missing else '0'
            content=content.replace(head,head+f'\nif std::env::var("CS_SKIP").as_deref()==Ok("{fn}"){{eprintln!("bypassed {fn}");return Ok({value})}}')
    Path("ffi.rs").write_text(content)
    run('rustc','--edition=2024','--crate-name','scope_ffi','--crate-type=rlib','ffi.rs','-O','-L',work,'-l','static=scope','-o','libscope_ffi.rlib')
    return names
def timings():
    samples=[]
    for i in range(6):
        row={}
        for exe in (['probe','adapted'] if i%2==0 else ['adapted','probe']):
            log=Path(exe+'.ns')
            with log.open('wb') as stdout:
                cmd=['./'+exe,'bench']
                if sys.platform=='linux':cmd=['time','-f','%M','-o',exe+'.rss']+cmd
                p=sp.Popen(cmd,stdout=stdout)
                _,code,ru=os.wait4(p.pid,0)
                p.returncode=os.waitstatus_to_exitcode(code)
                assert p.returncode==0
            row[exe]={'ns':int(log.read_text()),'peak_rss_bytes':int(Path(exe+'.rss').read_text())*1024 if sys.platform=='linux' else ru.ru_maxrss}
        print(row,flush=True)
        if i:samples.append(row)
    Path('bench.json').write_text(json.dumps(dict(workload="10000 clone and resolve local timeline P",host=ev['host'],compiler=ev['compiler'],rustc=ev['rustc'],samples=samples,scale_ns=ev["scale_ns"]),indent=2)+'\n')
    print(work/'bench.json')
ev['compiler']=re.search(r'git=(\w+)',run(laser,'--version')).group(1)
assert ev['compiler']==env['K_PIN']
ev['exact3']=env['EXACT3_PIN']
run('python3','-B',oracle/'vendor.py')
ev['base']=run('python3','-B',src.parents[2]/'base/refresh.py',src.parent/'vendor/base').strip().splitlines()[-1].rsplit(': ',1)[-1]
print('base',ev['base'],flush=True)
code=join()
Path('scope.lsrk').write_text(code)
stage='rung1'
verify=run(laser,'verify','scope.lsrk','--lean',name='verify.log')
ok,n=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
ev['lean']=dict(approved=ok,residual=n-ok)
run(laser,'build','scope.lsrk','--release','--lean','--target=native64','--emit-abi',work/'abi','--static-lib',work/'libscope.a',name='native.log')
if not bench:
    exports=['scope_literal_roles','rescope','implicit_notfound','implicit_notfound_view','resolve_clock_timelines','summary','scope_collect']
    wasm=run(laser,'build','scope.lsrk','--release','--lean','--target=wasm32',*[x for fn in exports for x in ('--wasm-export','laser_cs_'+fn)],name='wasm.log')
    run('python3','-B',src.parent/'oracle/join.py',work,'lex','tree','members','walk','scope')
    ev['graph']={}
    for t in ['native64','wasm32']:
        result=run(laser,'build','graph.lsrk','--release','--lean','--target='+t,name=t+'.log')
        approved,sites=map(int,re.search('LEAN (\\d+)/(\\d+)',result).groups())
        ev['graph'][t]=dict(approved=approved,residual=sites-approved)
if mode==['build']:
    report()
    sys.exit()
root=Path(env['RUST_TREE']).resolve()
ev['rustc']=run('rustc','--version').strip()
assert ev['rustc'].split()[1]==env['RUSTUP_TOOLCHAIN'],ev['rustc']
stage='oracle'
libs=[Path(f) for r in artifacts(cargo('build','--release','-p','contract-syntax','--message-format=json',cwd=root,name='cargo.log')) for f in r.get('filenames',[]) if f.endswith('.rlib')]
syntax,=[p for p in libs if p.name.startswith('libcontract_syntax')]
motion,=[p for p in libs if p.name.startswith('libexact_motion')]
deps=[x for d in sorted({p.parent for p in libs}) for x in ('-L',f'dependency={d}')]
def driver(name,lib=syntax,exe=None):
    run('rustc','--edition=2024','-O','-Cpanic=abort',name+'.rs',*deps,'-L',work,'--extern',f'contract_syntax={lib}','--extern',f'exact_motion={motion}','--extern','scope_ffi=libscope_ffi.rlib','-o',exe or name)
names=binding(not bench)
rust=root/'contract/syntax/src'
for file in ['clock.rs','roles.rs','probe.rs']:shutil.copyfile(oracle/file,file)
shutil.copyfile(rust/'scope/motion.rs','motion.rs')
summary=(rust/'scope/summary.rs').read_text().split('let src = r#"')[1].split('"#;')[0]
Path('summary.contract').write_text(summary)
driver('probe')
reference=run('./probe',name='ref.txt')
ev['probes']=len(reference.splitlines())
ev['probe_sha256']=sha('ref.txt')
if bench:
    shutil.copytree(root/'contract/syntax/src','work/contract/syntax/src')
else:
    exec((oracle/'differential.py').read_text())
run('python3','-B',oracle/'adapter/install.py')
stage='adapter'
run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name','contract_syntax','--crate-type=rlib','work/contract/syntax/src/lib.rs','-L',work,'--extern','scope_ffi=libscope_ffi.rlib','--extern',f'exact_motion={motion}',*deps,'-o','libadapt.rlib')
driver('probe',work/'libadapt.rlib','adapted')
run('./adapted',name='adapted.txt')
compare('ref.txt','adapted.txt')
shutil.copyfile(oracle/'scale.rs','scale.rs')
ev['scale_ns']={}
for exe,lib in [('stock_scale',syntax),('adapted_scale',work/'libadapt.rlib')]:
    driver('scale',lib,exe)
    output=run('./'+exe)
    ev['scale_ns'][exe]=dict((n,int(t)) for n,t in re.findall(r'^ns (\d+) (\d+)$',output,re.M))
    data=re.sub(r'^ns .*?\n','',output,flags=re.M)
    assert len(data.splitlines())==15000
    Path(exe+'.txt').write_text(data)
compare('stock_scale.txt','adapted_scale.txt')
ev['scale_sha256']=sha('stock_scale.txt')
print(ev['scale_ns'],flush=True)
if bench:
    timings()
    sys.exit()
exec((oracle/'integrate.py').read_text())
report()
