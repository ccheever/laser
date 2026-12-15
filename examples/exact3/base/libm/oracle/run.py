import csv, hashlib, json, os, platform, re, shutil, subprocess as sp, sys, tempfile
from pathlib import Path

root = Path.cwd()
tree = Path(os.environ['RUST_TREE'])
target = Path(os.environ['CARGO_TARGET_DIR'])
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(dir=target.parent,prefix='scalar_'))
os.environ['TMPDIR']=str(work)
if platform.system()=="Darwin":
    # The installed LLD cannot read the SDK arm64e.x1 TAPI stubs.
    (work/"clang").write_text("#!"+sys.executable+"\nimport sys, os\nos.execv("+repr(shutil.which("clang"))+", ['clang']+[x for x in sys.argv[1:] if x!='-fuse-ld=lld'])\n")
    (work/"clang").chmod(0o755)
    os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]
laser = os.environ['LASER']
pin=(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip() if 'KPORT' in os.environ else os.environ['LASER_PIN']
assert 'name = "libm"\nversion = "0.2.16"' in (tree/'Cargo.lock').read_text()
rows = list(csv.DictReader(open('coverage.csv')))
names = [r['rust_path'].split('::')[-1]+('f' if 'f32::' in r['rust_path'] else '') for r in rows]
source = '\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk')))
enabled = [i for i,n in enumerate(names) if 'pub fn base_'+n+'(' in source]
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
evidence = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',compiler_pin=pin,
    libm='0.2.16',host=platform.platform(),sha256=hashlib.sha256(source.encode()).hexdigest())
commands=[]
def run(*args,fail=False,**kw):
    commands.append(' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR').replace(str(tree),'$RUST_TREE'))
    p=sp.run(args,text=True,stdout=sp.PIPE,stderr=sp.STDOUT,**kw)
    if bool(p.returncode)!=fail:
        print(p.stdout[-4000:],file=sys.stderr)
        raise RuntimeError(commands[-1])
    return p.stdout

def signature(i):
    f=names[i//2*2]
    arity={'hypot':2,'copysign':2,'fma':3,'atan2':2,'fmod':2,'pow':2,'rem_euclid':2,'powi':2,'sincos':2}.get(f,1)
    labels=['y','x'] if f=='atan2' else ['x','y','z'][:arity]
    if f=='sincos': labels[1]='cosine'
    if f=='powi': labels[1]='n'
    return f,labels,32 if i%2 else 64

def dispatch():
    code=['include!(env!("BINDINGS"));','const NAMES: &[&str]=&'+json.dumps(names)+';']
    if mode=='volume':code.append('mod checked {include!(env!("CHECKED"));}')
    for method in ['reference','kernel','platform_math']+(['forced'] if mode=='volume' else []):
        code.append(f'fn {method}(id:usize,a:Words)->u64 {{match id {{')
        for i in enabled:
            f,labels,w=signature(i)
            args=[f'a[{j}] as u{w}' for j in range(len(labels))]
            if f=='powi': args[1]='a[1] as i32'
            if f=='sincos': args[1]='a[1]&1!=0'
            if method in ('kernel','forced'):
                call=f'ffi::base_{names[i]}({",".join(args)}).unwrap() as u64'
                if method=='forced':call='checked::'+call
            else:
                params=[f'f{w}::from_bits({a})' if ' as u' in a else a for a in args]
                if f=='sincos': params.pop()
                call=rows[i]['rust_path'].removeprefix('std::')+'('+','.join(params)+')'
                if f=='sincos': call='{let (s,c)='+call+';if a[1]&1!=0{c}else{s}}'
                if method=='platform_math':
                    if f=='sincos':
                        call='{let(s,c)='+params[0]+'.sin_cos();if a[1]&1!=0{c}else{s}}'
                    elif not rows[i]['rust_path'].startswith('std'):
                        symbol=names[i].replace('roundeven','rint')
                        ty='f'+str(w)
                        sig=','.join(label+':'+ty for label in labels)
                        call='{extern "C" {fn '+symbol+'('+sig+')->'+ty+';}unsafe{'+symbol+'('+','.join(params)+')}}'
                call+='.to_bits() as u64' 
            code.append(f'{i}=>{call},')
        code.append('_=>unreachable!()}}')
    if mode!='volume':code.append('fn forced(_:usize,_:Words)->u64 { unreachable!() }')
    (work/'calls.rs').write_text('\n'.join(code))

def build():
    src=work/'scalar.lsrk'
    src.write_text(source)
    evidence['rung1']=dict(commands=commands)
    for arch in ['native64','wasm32']:
        v=json.loads(run(laser,'verify',src,'--target='+arch,'--lean','--json'))
        assert v['ok'] and v['lean_certify_ok']
        a=v['lean_approved_sites']
        evidence['rung1'][arch]=dict(approved=a,residual=v['lean_total_sites']-a)
    run(laser,'build',src,'--release','--lean','--emit-abi',work)
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'scalar.wasm')
    run('clang','-ffp-contract=off','-fno-fast-math','-O3','-c',work/'scalar.c','-o',work/'scalar.o')
    run('ar','rcs',work/'libscalar.a',work/'scalar.o')
    dispatch()
    os.environ.update(CALLS=str(work/'calls.rs'),BINDINGS=str(work/'scalar.rs'))
    extra=[]
    if mode=='volume':
        d=work/'forced'
        d.mkdir()
        run(laser,'build',src,'--release','--lean','--force-all-checks','--symbol-prefix','checked_','--emit-abi',d)
        os.environ['CHECKED']=str(d/'scalar.rs')
        opts=['-fsanitize=address,undefined','-fno-sanitize-recover=all','-ffp-contract=off','-fno-fast-math']
        run('clang',*opts,'-O2','-c',d/'scalar.c','-o',d/'scalar.o')
        run('ar','rcs',work/'libforced.a',d/'scalar.o')
        extra=['-lstatic=forced','-Clinker=clang','-Clink-arg=-fsanitize=address,undefined']
        if platform.system()=='Darwin':
            lib=Path(run('clang','-print-resource-dir').strip())/'lib/darwin'
            extra.extend(['-L'+str(lib),'-ldylib=clang_rt.asan_osx_dynamic','-Clink-arg=-Wl,-rpath,'+str(lib)])
        batch=work/'batch.lsrk'
        code=[source]
        for i in enabled:
            f,labels,w=signature(i)
            args=[]
            for j,label in enumerate(labels):
                val=f'data[off+%{j}]'
                if w==32:val='as_u32('+val+')'
                if label=='cosine':val='('+val+'&1)!=0'
                if label=='n':val='as_i32('+val+')'
                args.append(label+': '+val)
            code.append(f"""@export_abi
pub fn batch_{names[i]}(data: Slice[u64]) -> u32:
	facets fuel
	let n=data.len/4
	for i in 0..<n:
		let off=i*%4
		let answer=base_{names[i]}({', '.join(args)})
		if as_u64(answer)!=data[off+%3]: return i+%1
	return 0
""")
        batch.write_text('\n'.join(code))
        run(laser,'build',batch,'--release','--lean','--target=wasm32','-o',work/'batch.wasm')
    run('cargo','rustc' ,'--manifest-path','oracle/Cargo.toml','--release','--offline','--locked','--','-L'+str(work),'-lstatic=scalar',*extra)
    shutil.copy2(target/'release/scalar-oracle',binary)

binary=work/'driver'
def vectors(i):
    name=names[i]
    f,labels,w=signature(i)
    data=run(binary,'vectors',name)
    (work/(name+'.txt')).write_text(data)
    tests=[]
    unique={}
    for line in data.splitlines():
        key=tuple(line.split()[:len(labels)])
        unique[key]=line
    for j,line in enumerate(unique.values()):
        args=list(map(int,line.split()))
        mask=(1<<w)-1
        terms=[]
        for k,l in enumerate(labels):
            val=hex(args[k]&mask)
            if l=='cosine':val=['false','true'][args[k]&1]
            if l=='n':val='as_i32('+hex(args[k]&0xffffffff)+')'
            terms.append(l+': '+val)
        if j%24==0:tests.append(f'pub fn test_base_{name}_{j}() -> bool:\n')
        tests[-1]+=f'\tif base_{name}({", ".join(terms)})!={hex(args[-1])}: return false\n'
    return ''.join(t+'\treturn true\n' for t in tests),len(unique)

def replay(i):
    name=names[i]
    tests,count=vectors(i)
    src=work/'cases.lsrk'
    src.write_text(source+'\n'+tests)
    output=run(laser,'test',src)
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',work/'cases.wasm')
    run('node','oracle/wasm.js',work/'cases.wasm')
    mutation=next(line.split('|') for line in Path('oracle/mutations.txt').read_text().splitlines() if line.startswith(name+'|'))
    _,old,new=mutation
    old=old.replace(r'\x7c','|')
    new=new.replace(r'\x7c','|')
    old+='\n'
    new+='\n'
    if old not in source:
        old,new=old.rstrip(),new.rstrip()
    assert source.count(old)==1,(name,old,source.count(old))
    src.write_text(source.replace(old,new)+'\n'+tests)
    bad=run(laser,'test',src,fail=True)
    assert 'test_base_'+name in bad,bad[:500]
    print(name,count,output.strip()[-100:],flush=True)
    return dict(vectors=count,tests=tests.count('pub fn'),mutation=old+' -> '+new,refused=True,wasm=True)

print(work,flush=True)
build()
from adapter import overlay
if mode in ('check','integrate','harvest'):
    commands=[]
    cap=overlay.overlay(run,work,rows,names,signature,True)
    evidence['harvest']=overlay.test(run,cap,True)
    evidence['harvest']['commands']=commands
    print(evidence['harvest'],flush=True)

def integration():
    global commands
    commands=[]
    dest=overlay.overlay(run,work,rows,names,signature,False)
    tests=overlay.test(run,dest,False)
    color=overlay.dependent(run,work,tree)
    evidence['rung3']=dict(commands=commands,libm=tests,exact_color=color)
    print(evidence['rung3'],flush=True)

if mode=='integrate':
    integration()
elif mode=='harvest':
    for i in enabled:sp.run([binary,'edges',names[i]])
elif mode in ('volume','platform'):
    count=sys.argv[2] if len(sys.argv)>2 else '200000000'
    for i in enabled:
        name=names[i]
        if len(sys.argv)>3 and name not in sys.argv[3:]:continue
        if mode=='platform':
            print(run(binary,mode,name,count),end='',flush=True)
            continue
        with sp.Popen([binary,mode,name,count],stdout=sp.PIPE) as proc:
            print(run('node','oracle/stream.js',work/'batch.wasm',name,count,stdin=proc.stdout),flush=True)
        assert proc.returncode==0
elif mode=='bench':
    print(run(binary,'bench','hypot',"262144"))
elif mode=='sample':
    for i in enabled:
        sp.run([binary,'edges',names[i]])
        p=sp.run([binary,'compare',names[i],sys.argv[2]])
else:
    commands=[]
    evidence['rung2']=dict(commands=commands)
    for i in enabled:
        evidence['rung2'][names[i]]=replay(i)
    integration()
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
