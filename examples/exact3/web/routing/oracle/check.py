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
        s = s.replace(env[key], '$'+key)
    return s

def run(*args, fail=False, **kw):
    label = clean(shlex.join(list(map(str,args))))
    stage['commands'].append(label)
    print(label[:145],flush=True)
    r = subprocess.run(args,text=True,capture_output=True,**kw)
    if bool(r.returncode)!=fail:
        raise RuntimeError(clean(r.stdout[-2200:]+r.stderr[-2000:]))
    return r.stdout

def stage_k():
    shutil.copy('../types.lsrk',w)
    for f in Path('vendor/base/006').glob('*.lsrk'):
        assert f.read_bytes()==(Path('../../base/snapshot/006')/f.name).read_bytes()
        shutil.copy(f,w)
    imports, lines = [], []
    for name in sorted(Path('.').glob('*.lsrk')):
        for line in name.read_text().splitlines():
            (imports if line.startswith('from ') else lines).append(line)
    k = w/'webrouting.lsrk'
    k.write_text('\n'.join(imports+lines)+'\n')
    return k

def build(k):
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
    (w/'reference.rs').write_text(code)
    for name in ['route-session','route-instances']:
        shutil.copy(src/(name+'.js'),w)
    shutil.copy('oracle/harvest.rs',w)
    run('rustc','--edition=2021','-O',w/'harvest.rs','-o',w/'harvest')
    v = run(w/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest': path.write_text(v)
    assert path.read_text()==v

def literal(h):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def replay(k,seed=False):
    cases = Path('oracle/vectors.tsv').read_text().splitlines()
    tests = []
    for i,line in enumerate(cases):
        op,flags,s,name,result = line.split('\t')
        size = len(result)//2
        call=f'web_routing_select(s: {literal(s)}, name: {literal(name)}, selected: {flags}, edit dst: buf.as_mut_slice())'
        tests.append(f'''pub fn test_web_routing_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,{max(1,size)}]=fixed_new()
\tlet n={call}
\treturn n=={size} and buf.as_slice().eq_at(0,{literal(result)})''')
    t = w/'replay.lsrk'
    body=k.read_text()
    if seed: body=body.replace('if yes:', 'if not yes:',1)
    t.write_text(body+'\n'+'\n'.join(tests)+'\n'+Path('oracle/private.lsrk').read_text())
    r=json.loads(run(laser,'test',t,'--json',fail=seed))
    if seed:
        assert not r['ok'] and r['failed']
        stage['refused']=['choice inversion']
    else:
        assert r['ok'] and r['passed']==t.read_text().count('pub fn test_web_')
        assert r['arms']==['native-o3','native-asan-ubsan','pilot']
        stage.update(vectors=len(cases),passed=r['passed'],arms=r['arms'])
        print(r['passed'],'passed')

def main():
    global stage
    k=stage_k()
    if mode=='replay': return replay(k)
    build(k)
    stage=data['rung2']={'commands':[]}
    reference()
    if mode=='bench':
        shutil.copy('oracle/bench.rs',w)
        run('rustc','--edition=2021','-O',w/'bench.rs','-L',w,'-lstatic=webrouting','-o',w/'bench')
        rows=[list(map(int,l.split())) for l in run(w/'bench').splitlines()]
        ratios=sorted(k/r for r,k,_ in rows)
        data['session_tabs_ns']={'order':['Rust','K','Rust repeat'],'pairs':rows,
            'output_capacity_bytes':(w/'route-session.js').stat().st_size,
            'ratio_median':ratios[7],'ratio_middle_half':[ratios[3],ratios[11]]}
        Path('baseline.json').write_text(json.dumps(data,indent=2)+'\n')
        print(data['session_tabs_ns'])
        return
    replay(k)
    replay(k,True)

try:
    main()
except Exception as e:
    data['failure']=clean(str(e) or repr(e))
    raise
finally:
    if mode=='check': Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
