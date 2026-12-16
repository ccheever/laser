import os,sys,shutil,subprocess,re,platform,hashlib,json
from join_wn import root,library,lower,Path
env=os.environ
src=root/'oracle'
mode=sys.argv[1] if len(sys.argv)>1 else ''
if mode in ('','integrate','bench','record','focused') and not env.get('RUST_TREE'):
    sys.exit('Set RUST_TREE to the pinned Exact3 checkout')
tree=Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
laser=str(Path(shutil.which(env['LASER'])).resolve())
env['LASER']=laser
for name in ('CARGO_TARGET_DIR','LASER_CACHE_DIR','LASER_LEAN_CHECK'):
    env[name]=str(Path(env[name]).resolve())
if tree:env['RUST_TREE']=str(tree)
work=Path(env['CARGO_TARGET_DIR'])/('wn-mutations' if 'KMUTATE_ROOT' in env else 'wn')
work.mkdir(exist_ok=True,parents=True)
os.chdir(work)
env['TMPDIR']=str(work)
commands=[]
def run(tag,*cmd,cwd=work):
    line=' '.join(map(str,cmd))
    if tree:line=line.replace(str(tree),'$RUST_TREE')
    commands.append(line.replace(str(src),'oracle').replace(str(work),'$WORK').replace(laser,'$LASER').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'))
    print(tag,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(tag+'.log').write_text(p.stdout)
    if p.returncode:sys.exit(p.stdout if len(p.stdout)<2600 else p.stdout[:1300]+p.stdout[-1300:])
    return p.stdout
def dependencies(test=False):
    action=['test','--no-run'] if test else ['build']
    cargo=run('test-deps' if test else 'cargo','cargo',*action,'--offline','--locked','--message-format=json','-p','contract-lower',cwd=tree)
    deps={}
    for line in cargo.splitlines():
        if not line.startswith('{'):continue
        j=json.loads(line)
        for f in j.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):deps[j['target']['name']]=Path(f)
        if j.get('reason')=='build-script-executed' and 'contract/lower' in j['package_id']:
            env['OUT_DIR']=j['out_dir']
            env['CARGO_PKG_VERSION']=j['package_id'].split('#')[-1].split('@')[-1]
    flags=[]
    for p in sorted(set(f.parent for f in deps.values())):flags.extend(['-L','dependency='+str(p)])
    for name in 'contract_lower contract_syntax contract_types contract_analyze exact_kernel_style exact_svg_file exact_plan exact_route exact_motion exact_num exact_color exact_forma icu_locale sha2 serde_json'.split():
        flags.extend(['--extern',name+'='+str(deps[name])])
    assert env.get('CARGO_PKG_VERSION')
    return flags

def harvest():
    flags=dependencies()
    # Expose the private visitors to the harness within their original module.
    shutil.copytree(tree/'contract/lower/cldr','cldr',dirs_exist_ok=True)
    shutil.copytree(tree/'contract/lower/src','ref',dirs_exist_ok=True)
    shutil.copy(src/'adapter/project.rs','ref/warnings/project.rs')
    from programs import programs
    Path('ref/warnings/programs.rs').write_text(json.dumps(programs(tree),ensure_ascii=False))
    shutil.copy(src/'vectors.rs','ref/warnings/vectors.rs')
    with open('ref/warnings.rs','a') as f:f.write('\nmod project; mod vectors; pub(crate) fn harvest(){vectors::run()}\n')
    with open('ref/lib.rs','a') as f:f.write('\nfn main(){let _=contract_lower::MAX_WARNINGS; warnings::harvest()}\n')
    run('harness','rustc','--edition=2021','--crate-name','reference','ref/lib.rs',*flags,'-o','reference')
    return ''.join(sorted(set(run('answers','./reference').splitlines(True))))

def literal(h):return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def suite(raw):
    tests=(src/'tests.lsrk').read_text()
    import struct
    groups=[]
    for line in raw.splitlines():
        op,*args=line.split('\t')
        args=list(map(bytes.fromhex,args))
        entry=struct.pack('<IIIII',int(op),*map(len,args))+b''.join(args)
        if not groups or len(groups[-1])+len(entry)>24000:groups.append(bytearray())
        groups[-1].extend(entry)
    for i,g in enumerate(groups):
        tests+=f'\npub fn test_cl_wn_{i}() -> bool:\n  facets fuel\n  return cl_wn_batch({literal(g.hex())})\n'
    return tests

def integration():
    from adapter import install
    os.environ['RUST_TEST_THREADS']='2'
    results=install.test(work,tree,run)
    return dict(results=results,commands=commands[:],library=hashlib.sha256(Path('libnav.a').read_bytes()).hexdigest(),vectors=hashlib.sha256((src/'vectors.tsv').read_bytes()).hexdigest())

version=run('laser-version',laser,'--version')
pin=re.search(r'git=([0-9a-f]{40})',version)[1]
assert pin==env['K_PIN'],version
shutil.copy(lower/'types.lsrk','.')
# Compare the six actual parent imports with the newest published bytes.
if mode in ('','build'):
    snapshots=lower.parents[1]/'base/snapshot'
    newest=max(d for d in snapshots.iterdir() if d.is_dir() and d.name.isdigit())
    for stem in ('fields','text','checksum','radix','cursor','number'):
        file=stem+'.lsrk'
        assert (lower/'vendor/base'/file).read_bytes()==(newest/file).read_bytes(),file
        print(file,'snapshot',newest.name,flush=True)
    spelling=Path('vendor/contract/syntax/tree/spelling.lsrk')
    assert (root/spelling).read_bytes()==(lower/spelling).read_bytes()
source=library()
Path('nav.lsrk').write_text(source)
build=[laser,'build','nav.lsrk','--release','--lean','--static-lib','libnav.a','--emit-abi','abi']
def measure_chains():
    shutil.copy(src/'chains.rs','chains.rs')
    run('chain-driver','rustc','--edition=2024','-Awarnings','-O','chains.rs','-L','.','-lstatic=nav')
    cases=[list(map(int,l.split())) for l in run('chain-result','./chains').splitlines()]
    assert [n for n,_ in cases]==[200,800,2000]
    print('chain sizes and nanoseconds',cases,flush=True)
    return cases
def chain_inputs():
    env['WN_CHAIN']='1'
    try:
        run('chains','./reference')
    finally:
        del env['WN_CHAIN']
if mode=='focused':
    Path('vectors.tsv').write_text(harvest())
    chain_inputs()
    sys.exit()
if mode=='integrate':
    run('native',*build)
    Path('integration.json').write_text(json.dumps(integration(),indent=2))
    sys.exit()
if mode=='bench':
    import bench
    run('native',*build)
    bench.measure(tree,dependencies(),run);sys.exit()
if mode=='mutate':
    import mutate
    mutate.mutations(work)
    mutate.diagnostic_faults(work,laser,(src/'vectors.tsv').read_text()+(src/'stock.tsv').read_text(),source);sys.exit()
if mode=='build':
    print(run('native',*build));sys.exit()
if mode not in ('','record','replay','k','stock','probe'):
    sys.exit('expected build, focused, record, replay, k, stock, probe, mutate, integrate, bench or no argument')
if mode in ('','record'):
    import capture, unicode_tables
    scalars=unicode_tables.check(run)
    raw=harvest()
    if mode=='record':
        collected,tests_in_rust,calls=capture.capture(work,tree,dependencies(test=True),run)
        Path('vectors.tsv').write_text(raw)
        Path('stock.tsv').write_text(collected)
        sys.exit()
    assert raw==(src/'vectors.tsv').read_text(),'Rust answers changed'
    # Capture and replay use separate files. Join before any mutation or
    # adapter work so a changed Rust answer always invalidates the run.
    from concurrent.futures import ThreadPoolExecutor
    executor=ThreadPoolExecutor(max_workers=1)
    pending=executor.submit(lambda:capture.capture(work,tree,dependencies(test=True),run))
    collected=(src/'stock.tsv').read_text()
else:
    raw=(src/'vectors.tsv').read_text()
    collected=(src/'stock.tsv').read_text()
if mode=='probe':
    import mutate
    mutate.probe(work,laser,raw+collected,source)
    sys.exit()
def replay(name,corpus):
    tests=suite(corpus)
    path=Path(name+'.lsrk')
    path.write_text(source+tests)
    names=re.findall(r'pub fn (test_cl_wn_\w+)',tests)
    result=json.loads(run(name+'-parity',laser,'test',path,'--pilot-fuel','200000000',
        '--native-timeout-ms','3600000','--json'))
    assert result['ok'] and result['entry_errors']==0 and result['failed']==0
    entry,=result['entries']
    assert Path(entry['path'])==path and entry['status']=='complete'
    assert all(t['status']=='passed' for t in entry['tests'])
    passed=result['passed']
    assert passed==len(entry['tests']) and names
    assert set(names)<={t['name'] for t in entry['tests']}
    print(name,passed,result['arms'],flush=True)
    if mode=='replay':return
    path.write_text(source+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
    run(name+'-wasm',laser,'build',path,'--release','--lean','--target=wasm32',*[f for n in names for f in ['--wasm-export','laser_'+n]])
    run(name+'-node','node',src/'wasm.js',str(len(names)),name+'.wasm')
    return dict(vectors=len(corpus.splitlines()),passed=passed,wasm=len(names))
if mode=='stock':
    stock=replay('stock',collected)
    Path('stock.json').write_text(json.dumps(dict(stock=stock,commands=commands,stock_sha256=hashlib.sha256(collected.encode()).hexdigest()),indent=2))
    print(stock)
    sys.exit()
first=replay('suite',raw)
stock=replay('stock',collected)
if mode=='replay':sys.exit()
if not mode:
    observed,tests_in_rust,calls=pending.result()
    executor.shutdown()
    assert collected==observed,'Rust test inputs or answers changed'
native=run('native',*build)
approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',native).groups())
assert env['K_PIN'][:12] in Path('abi/nav.rs').read_text().splitlines()[0]
report=dict(host=platform.platform(),rustc=run('rust','rustc','--version').strip(),laser=pin,exact3=env['EXACT3_PIN'],
 compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),joined_sha256=hashlib.sha256(source.encode()).hexdigest(),
 vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),commands=commands,rung1=dict(approved=approved,residual=sites-approved),replay=first,stock=stock,stock_sha256=hashlib.sha256(collected.encode()).hexdigest())
print(report['rung1'],first,stock,flush=True)
if mode=='k':Path('k.json').write_text(json.dumps(report,indent=2)+'\n')
if not mode:
    import mutate
    report['unicode_scalars']=scalars
    chain_inputs()
    report['derive_chains_ns']=measure_chains()
    report['rung2']=mutate.mutations(work)
    report['diagnostic_faults']=mutate.diagnostic_faults(work,laser,raw+collected,source)
    report['rung3']=integration()['results']
    report['capture']=dict(tests=tests_in_rust,calls=calls,distinct_across_both=len(set((raw+collected).splitlines())))
    assert report['rung3']['contract-lower']['tests']==tests_in_rust
    assert report['rung3']['contract-lower']['calls']==calls
    assert report['rung3']['contract-lower']['ops']==[3,6,7,8,9,10]
    for controls in ('WN_BYPASS=OP','WN_RESTORE=OP','WN_RESTORE=OP WN_BYPASS=OP'):
        commands.append(controls+' contract_lower --exact warnings::wn_vector_replay --nocapture')
    assert run('laser-final',laser,'--version')==version,'compiler changed during check'
    out=work/'evidence.json'
    out.write_text(json.dumps(report,indent=2)+'\n')
    print('Evidence',out,flush=True)
