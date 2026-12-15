import socket
import csv, hashlib, json, os, platform, re, shutil, subprocess as sp, sys, tempfile
from pathlib import Path

root = Path.cwd()
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
tree = Path(os.environ.get('RUST_TREE','.')).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(dir=target.parent,prefix='scalar_'))
os.environ['TMPDIR']=str(work)
if platform.system()=="Darwin":
    # The installed LLD cannot read the SDK arm64e.x1 TAPI stubs.
    (work/"clang").write_text("#!"+sys.executable+"\nimport sys, os\nos.execv("+repr(shutil.which("clang"))+", ['clang']+[x for x in sys.argv[1:] if x!='-fuse-ld=lld'])\n")
    (work/"clang").chmod(0o755)
    os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]
laser = os.environ.get('LASER','laser')
pin = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
if mode!='platform':
    if not pin:
        sys.exit('Set K_PIN or LASER_PIN to the compiler commit')
    assert 'name = "libm"\nversion = "0.2.16"' in (tree/'Cargo.lock').read_text()
rows = list(csv.DictReader(open('coverage.csv')))
names = [r['rust_path'].split('::')[-1]+('f' if 'f32::' in r['rust_path'] else '') for r in rows]
source = '\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk')))
enabled = [i for i,n in enumerate(names) if 'pub fn base_'+n+'(' in source]
assert len(enabled)==len(names)==len(set(names))
assert all(names[i+1]==names[i]+'f' for i in range(0,len(names),2))
evidence = dict(rust_pin=os.environ.get('EXACT3_PIN'),compiler_pin=pin,
    rustc=sp.check_output(['rustc','--version'],text=True).strip(),nan_comparison='class',
    libm='0.2.16',host=platform.platform(),sha256=hashlib.sha256(source.encode()).hexdigest())
commands=[]
def run(*args,fail=False,structured=False,**kw):
    commands.append(' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR').replace(str(tree),'$RUST_TREE'))
    # Cargo lock notices and compiler diagnostics must never enter JSON.
    p=sp.run(args,text=True,stdout=sp.PIPE,stderr=sp.PIPE if structured else sp.STDOUT,**kw)
    if p.stderr:
        # Full runs combine both streams in a machine-readable volume log.
        with (work/'diagnostics.log').open('a') as log:
            print(commands[-1],p.stderr,sep='\n',file=log)
        if p.returncode:
            print(p.stderr,end='',file=sys.stderr)
    if bool(p.returncode)!=fail:
        print(p.stdout[:1000],p.stdout[-3000:],file=sys.stderr)
        raise RuntimeError(commands[-1])
    return p.stdout

def signature(i):
    f=names[i//2*2]
    arity={'fmin':2,'fmax':2,'hypot':2,'copysign':2,'fma':3,'atan2':2,'fmod':2,'pow':2,'rem_euclid':2,'powi':2,'sincos':2}.get(f,1)
    labels=['y','x'] if f=='atan2' else ['x','y','z'][:arity]
    if f=='sincos': labels[1]='cosine'
    if f=='powi': labels[1]='n'
    return f,labels,32 if i%2 else 64

def dispatch():
    code=['include!(env!("BINDINGS"));','const NAMES: &[&str]=&'+json.dumps(names)+';']
    if mode=='volume':code.append('mod checked {include!(env!("CHECKED"));}')
    for method in ['reference','kernel','platform_math']+(['forced'] if mode=='volume' else []):
        if method=='kernel' and mode=='platform':
            code.append('fn kernel(_:usize,_:Words)->u64 { unreachable!() }')
            continue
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
    if mode=='platform':code.pop(0)
    (work/'calls.rs').write_text('\n'.join(code))

def build():
    src=work/'scalar.lsrk'
    src.write_text(source)
    evidence['rung1']=dict(commands=commands)
    for arch in ['native64','wasm32']:
        v=json.loads(run(laser,'verify',src,'--target='+arch,'--lean','--json',structured=True))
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
        code=[source,WORD]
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
		if not replay_equal_{w}(actual: answer,expected: as_u{w}(data[off+%3])): return i+%1
	return 0
""")
        batch.write_text('\n'.join(code))
        run(laser,'build',batch,'--release','--lean','--target=wasm32','-o',work/'batch.wasm')
    run('cargo','rustc' ,'--manifest-path','oracle/Cargo.toml','--release','--offline','--locked','--','-L'+str(work),'-lstatic=scalar',*extra)
    shutil.copy2(target/'release/scalar-oracle',binary)

binary=work/'driver'
from replay import replay, WORD, audit_mutations

if mode=='platform':
    dispatch()
    os.environ['CALLS']=str(work/'calls.rs')
    run('cargo','build','--manifest-path','oracle/Cargo.toml','--release','--offline','--locked')
    shutil.copy2(target/'release/scalar-oracle',binary)
else:
    print(work,flush=True)
    (work/'identity.json').write_text(json.dumps(evidence))
    build()
from adapter import overlay
if mode in ('check','integrate','harvest','freeze'):
    commands=[]
    cap=overlay.overlay(run,work,rows,names,signature,True)
    evidence['harvest']=overlay.test(run,cap,True)
    evidence['harvest']['commands']=commands
    print(evidence['harvest'],flush=True)

def integration():
    global commands
    commands=[]
    dest=overlay.overlay(run,work,rows,names,signature,False)
    tests,docs=overlay.test(run,dest,False)
    public=overlay.public_calls(run,dest,work,names,rows,signature,laser,source)
    color=overlay.dependent(run,work,tree)
    game=overlay.game(run,work,tree)
    exhaustive=overlay.exhaustive_sqrt(run,work)
    assert tests==evidence["harvest"]["tests"]
    assert docs==evidence["harvest"]["doctests"]
    # Use the locally enabled suites as controls for host-gated tests.
    control=work/'control'
    control.mkdir()
    shutil.copytree(work/'bypass',control/'adapter')
    reference_color=overlay.dependent(run,control,tree)
    reference_game=overlay.game(run,control,tree)
    assert (color,game)==(reference_color,reference_game)
    evidence['rung3']=dict(commands=commands,libm=tests,libm_doctests=docs,
        exact_color=color,exact_game_math=game,game_sqrt_patterns=exhaustive,
        public_adapter=public,reference_color=reference_color,reference_game_math=reference_game)
    print(evidence['rung3'],flush=True)

if mode=='integrate':
    integration()
elif mode=='freeze':
    import mutate
    for name in names:
        (work/(name+'.txt')).write_text(run(binary,'vectors',name))
    print('Froze',mutate.freeze(work),'vectors')
elif mode=='harvest':
    for i in enabled:sp.run([binary,'edges',names[i]],check=True)
elif mode in ('volume','platform'):
    count=sys.argv[2] if len(sys.argv)>2 else '200000000'
    if set(sys.argv[3:])-set(names):
        sys.exit('unknown entry')
    for i in enabled:
        name=names[i]
        if len(sys.argv)>3 and name not in sys.argv[3:]:continue
        if mode=='platform':
            if not rows[i]['rust_path'].startswith('libm::'): continue
            print(run(binary,mode,name,count),end='',flush=True)
            continue
        # A socket pair keeps the two heavy processes local and allows
        # larger buffered writes than the Darwin pipe under contention.
        rx, tx = socket.socketpair()
        with rx, tx:
            for sock, opt in [(tx,socket.SO_SNDBUF),(rx,socket.SO_RCVBUF)]:
                try:
                    sock.setsockopt(socket.SOL_SOCKET,opt,4<<20)
                except OSError:
                    pass  # OS buffer limit, keep its default
            with sp.Popen([binary,mode,name,count],stdout=tx) as proc:
                tx.close()
                try:
                    print(run('node','oracle/stream.js',work/'batch.wasm',name,count,stdin=rx),flush=True)
                finally:
                    rx.close()
        assert proc.returncode==0
elif mode=='pilot':
    from replay import pilot
    count=int(sys.argv[2])
    start=int(sys.argv[3]) if len(sys.argv)>3 else 0
    group=enabled if len(sys.argv)<=4 else [names.index(name) for name in sys.argv[4:]]
    pilot(group,names,signature,source,run,work,binary,laser,count,start)
elif mode=='bench':
    print(run(binary,'bench','hypot',"262144"))
elif mode=='sample':
    for i in enabled:
        sp.run([binary,'edges',names[i]],check=True)
        sp.run([binary,'compare',names[i],sys.argv[2]],check=True)
else:
    commands=[]
    evidence['rung2']=dict(commands=commands)
    exhaustive=run(binary,'sqrt-all','sqrtf')
    assert exhaustive.strip()=='sqrtf 4294967296'
    for j in range(0,len(enabled),12):
        replay(enabled[j:j+12],names,signature,source,run,work,binary,laser,evidence['rung2'])
    evidence['rung2']['sqrtf']['optimized_all_bits'] = 1 << 32
    import guards
    frozen = run('python3','oracle/mutate.py')
    evidence['frozen_vectors']=int(re.search(r'Passed (\d+) frozen vectors',frozen)[1])
    evidence['guards']=guards.verify(source,run,work,laser)
    evidence['audit_mutations']=audit_mutations(names,signature,source,run,work,laser)
    integration()
    assert all(evidence['rung2'][n]['refused'] and evidence['rung2'][n]['wasm'] for n in names)
    assert all(r['status']=='complete' and r['rung']==('3' if r['rust_path'].startswith('libm::') else '2') for r in rows)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
