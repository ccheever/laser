from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys, shlex

env = os.environ
w = Path(env['TMPDIR'])
rust = Path(env['RUST_TREE'])
src = rust/'web/src'
laser = env['LASER']
mode = sys.argv[1]
data = {'host':platform.platform(), 'rust_pin':env['EXACT3_PIN'], 'compiler_pin':env['K_PIN']}
stage = data['rung1'] = {'commands':[]}

def clean(s):
    for key in ('TMPDIR','RUST_TREE','LASER','CARGO_TARGET_DIR','HOME'):
        if env.get(key): s = s.replace(env[key], '$'+key)
    return re.sub(r'(?m)[ \t]+$', '', s)

def run(*args, fail=False, stderr_only=False, **kw):
    label = clean(shlex.join(list(map(str,args)))).replace(sys.executable,'python3')
    stage['commands'].append(label)
    print(label[:145],flush=True)
    r = subprocess.run(args,text=True,capture_output=True,**kw)
    if bool(r.returncode)!=fail:
        raise RuntimeError(clean(r.stdout[-2200:]+r.stderr[-2000:]))
    return r.stderr if stderr_only else r.stdout

def build(k):
    if mode!='build':
        data['rustc'] = run('rustc','--version').strip()
        assert data['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    stage['sha256'] = hashlib.sha256(k.read_bytes()).hexdigest()
    for target,flags in [('native',['--emit-abi',w,'--static-lib',w/'libwebrouting.a']),
                         ('wasm32',['--target=wasm32','-o',w/'webrouting.wasm'])]:
        log = run(laser,'build',k,'--release','--lean',*flags)
        a,t = map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target] = dict(approved=a,residual=t-a)

def reference():
    routes = (src/'routes.rs').read_text()
    code = routes[routes.index('pub(crate) fn select_template'):routes.index('// These hooks apply')]
    requests=(src/'route_requests.rs').read_text()
    events=(src/'events.rs').read_text()
    def section(a,b):
        return requests[requests.index(a):requests.index(b,requests.index(a))]
    start=events.index('pub(crate) fn replace_once')
    code+='mod active { pub mod events { '+events[start:events.index('\n}',start)+2]+' }}\n'
    code+='mod requests { use crate::active;\n'
    code+=section('const RETIRE_LAUNCH','#[derive(Default)]')
    code+=section('fn launch_template','#[allow(clippy::too_many_arguments)]')
    code+=section('fn startup_carrier','#[cfg(test)]\n#[path')
    code+='}\n'
    # Only visibility changes in the scratch module containing the private entry points.
    code=code.replace('\nfn launch_template','\npub fn launch_template').replace('\nfn transport_with_headers','\npub fn transport_with_headers')
    (w/'reference.rs').write_text(code)
    for name in ['route-session','route-instances','app-mutation','request-transport','route-request-launch','mutation']:
        shutil.copy(src/(name+'.js'),w)
    shutil.copy('oracle/harvest.rs',w)
    run('rustc','--edition=2021','-O',w/'harvest.rs','-o',w/'harvest')
    v = run(w/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode in ('harvest','templates'): path.write_text(v)
    assert path.read_text()==v
    import options
    options.collect(w,src,run,mode in ("templates","harvest"))

def literal(h):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def replay(k,seed=False):
    cases = Path('oracle/vectors.tsv').read_text().splitlines()
    tests = []
    for i,line in enumerate(cases):
        op,flags,s,name,result = line.split('\t')
        size = len(result)//2
        call=f'web_routing_select(s: {literal(s)}, name: {literal(name)}, selected: {flags}, edit dst: buf.as_mut_slice())'
        if op in ('sender','sender_checked','boot'):
            call=f'web_routing_{op}(s: {literal(s)}, flags: {flags}, edit dst: buf.as_mut_slice())'
        if op=='attach':
            call=f'web_routing_attach(startup: {flags}, edit dst: buf.as_mut_slice())'
        if op=='wire':
            call=f'web_route_requests_emit(s: {literal(s)}, flags: {flags}, edit detail: detail.as_mut_slice(), edit dst: buf.as_mut_slice())'
        check=f'n=={size} and buf.as_slice().eq_at(0,{literal(result)})'
        if bytes.fromhex(result)==b'REFUSE': check='n==-3'
        if op=='sender_checked' and bytes.fromhex(result)==b'PANIC': check='n==-11'
        if op!='select': size=max(size,len(s)//2)+4096
        tests.append(f'''pub fn test_web_routing_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,{max(1,size)}]=fixed_new()
\tvar detail: FixedArray[u32,1]=fixed_new()
\tlet n={call}
\treturn {check}''')
    from options import cases as writer_cases
    options=list(writer_cases())
    for op,flags,args,expected in options:
        tests.append(f"""pub fn test_web_routing_{op}_{flags}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,4096]=fixed_new()
	let n=web_routing_{op}(flags: {flags}, {args}, edit dst: buf.as_mut_slice())
	return n=={len(expected)//2} and buf.as_slice().eq_at(0,{literal(expected)})""")
    from fixtures import tests as term_tests
    tests+=term_tests(literal)
    t = w/'replay.lsrk'
    body=k.read_text()
    if seed:
        body=body.replace('if yes:', 'if not yes:',1).replace('launch.attach();queueMicrotask','launch.skip();queueMicrotask',1)
        body=body.replace("redirect:'error'","redirect:'wrong'").replace('if t.modules==1:', 'if t.modules==0:',1)
        body=body.replace('name: b"work", yes: (flags&1)!=0','name: b"work", yes: (flags&1)==0')
    from limits import cursor_cases
    t.write_text(body+'\n'+'\n'.join(tests)+'\n'+Path('oracle/private.lsrk').read_text()+cursor_cases()+''.join('\n'+f.read_text() for f in sorted(Path('oracle/cases').glob('*.lsrk'))))
    r=json.loads(run(laser,'test',t,'--native-timeout-ms','3600000','--json',fail=seed))
    entry,=r['entries']
    assert Path(entry['path']).resolve()==t.resolve() and entry['status']=='complete',entry.get('error')
    assert not r['entry_errors'] and all(c['status'] in ('passed','failed') for c in entry['tests'])
    assert len(entry['tests'])==r['passed']+r['failed']
    if seed:
        assert not r['ok'] and r['failed']
        stage['combined_seed_failed_tests']=r['failed']
    else:
        assert r['ok'] and r['passed']==t.read_text().count('pub fn test_web_')
        assert r['arms']==['native-o3','native-asan-ubsan','pilot']
        stage.update(vectors=len(tests),templates=len(cases),writer_options=len(options),terms_and_paths=len(Path('oracle/fixture.jsonl').read_text().splitlines()),manifest_rows=len(Path('oracle/manifests.jsonl').read_text().splitlines()),passed=r['passed'],arms=r['arms'])
        print(r['passed'],'passed')

def mutations():
    from audit import verify
    stage['kmutate']=verify()
    print(stage['kmutate'],flush=True)

def main():
    global stage
    if mode=='publication-cost':
        from publication_cost import measure
        return measure(w,rust)
    import sources
    k=sources.stage(w,stage)
    if mode=='replay': return replay(k)
    if mode=='mutations': return mutations()
    if mode=='siblings':
        from siblings import join, exercise
        build(join(k))
        stage=data['providers']={'commands':[]}
        return exercise(w,rust,run,stage,clean)
    build(k)
    if mode=='build':
        (w/'build.json').write_text(json.dumps(data,indent=2)+'\n')
        return
    stage=data['rung2']={'commands':[]}
    reference()
    if mode=='templates': return
    if mode in ('bench','check','scale'):
        shutil.copy('oracle/scale.rs',w)
        run('rustc','--edition=2021','-O',w/'scale.rs','-L',w,'-lstatic=webrouting','-o',w/'scale')
        rows=[list(map(int,l.split())) for l in run(w/'scale').splitlines()]
        data['name_scale']={'columns':['names','routes','pair','rust_ns','k_ns','equality_checks','chain_visits','span_bytes'],'rows':rows}
        print('name scale',len(rows),'pairs',flush=True)
        if mode=='scale': return
    if mode=='bench':
        shutil.copy('oracle/bench.rs',w)
        run('rustc','--edition=2021','-O',w/'bench.rs','-L',w,'-lstatic=webrouting','-o',w/'bench')
        rows=[list(map(int,l.split())) for l in run(w/'bench').splitlines()]
        ratios=sorted(k/r for r,k,_ in rows)
        data['session_tabs_ns']={'order':['Rust','K','Rust repeat'],'pairs':rows,
            'output_capacity_bytes':(w/'route-session.js').stat().st_size,
            'ratio_median':ratios[7],'ratio_middle_half':[ratios[3],ratios[11]]}
        from fixtures import collect
        from generate import compare
        collect(w,rust,run,mode)
        data['seam_ns']=compare(w,src,run,stage,bench=True)
        Path('baseline.json').write_text(json.dumps(data,indent=2)+'\n')
        print(data['session_tabs_ns'])
        return
    if mode!='integration':
        from fixtures import collect
        collect(w,rust,run,mode)
        from boundary import check
        check(w,run,stage)
        from generate import compare
        compare(w,src,run,stage)
        shutil.copy('oracle/large.rs',w)
        run('rustc','--edition=2021','-O',w/'large.rs','-L',w,'-lstatic=webrouting','-o',w/'large',
            env=dict(os.environ,BINDINGS=str(w/'webrouting.rs')))
        stage['streamed_bytes']=int(run(w/'large'))
        assert stage['streamed_bytes']>2**32
        if mode=='generated': return
        replay(k)
        replay(k,True)
        stage['wasm']=int(run('node','oracle/wasm.mjs',w/'webrouting.wasm','extended'))
        assert stage['wasm']==stage['vectors']
    if mode in ('check','vectors'):
        mutations()
        (w/'vectors.json').write_text(json.dumps(data,indent=2)+'\n')
    if mode in ('check','integration'):
        from integration import integrate
        stage=data['rung3']={'commands':[]}
        integrate(w,rust,run,stage,clean,mode=='check')

try:
    main()
except Exception as e:
    data['failure']=clean(str(e) or repr(e))
    raise
finally:
    if mode=='siblings': Path('providers.json').write_text(json.dumps(data,indent=2)+'\n')
    if mode=='check': Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
