import os, json, hashlib, subprocess, platform, shutil, sys, re, shlex
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
evidence = dict(host=platform.platform(),compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
stage = evidence['rung1'] = dict(commands=[])

def clean(s):
    s=s.replace(sys.executable,'python3')
    for k in ['TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR','HOME']:
        if env.get(k):
            s = s.replace(env[k],'$'+k)
    return s

def run(*cmd, reject=False, **kwargs):
    label = clean(shlex.join(list(map(str,cmd))))
    stage['commands'].append(label)
    print(label[:128],flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, **kwargs)
    if bool(p.returncode)!=reject:
        raise RuntimeError(label+'\n'+p.stdout[-1500:]+p.stderr[-2500:])
    return p.stdout

def part(source,start,end):
    a=source.index(start)
    return source[a:source.index(end,a)]

def headers():
    # Crate-private pure functions and fixture constructors copied verbatim.
    src=(Path(env['RUST_TREE'])/'web/src/img_dims.rs').read_text()
    funcs=part(src,'const MAX_DIM','pub(crate) struct')+part(src,'fn valid','/// Resolve geometry')
    cases=part(src,'    fn minimal_png','    #[test]\n    fn seeded_tx_img_geometry')
    cases=cases.replace('    #[test]','').replace('decode(', 'captured(')
    wrapper='fn captured(data:&[u8])->Option<(u32,u32)>{emit(data);decode(data)}\n'
    rust=work/'headers.rs'
    rust.write_text(funcs+wrapper+cases+Path('oracle/headers.rs').read_text())
    run('rustc','--edition=2021','-O',rust,'-o',work/'headers')
    vectors=run(work/'headers')
    save('headers',vectors)
    # Rust's attribute scanner never advances on either malformed header.
    # An unexpected return, panic or failure to start must fail this check.
    stalls=[]
    for row in Path('oracle/svg-progress.tsv').read_text().splitlines():
        header,w,h=row.split(chr(9))
        cmd=[work/'headers',header]
        stage['commands'].append(clean(shlex.join(list(map(str,cmd)))))
        try:
            subprocess.run(cmd,check=True,timeout=2,capture_output=True)
        except subprocess.TimeoutExpired as e:
            assert e.stdout==b"ready\n",e.stdout
            stalls.append(dict(input=header,rust_timeout_seconds=2,k=[int(w),int(h)]))
        else:
            raise AssertionError('Rust SVG returned, recheck divergence: '+header)
    stage['svg_progress']=stalls
    return funcs+cases.split('fn seeded_tx_img_dims_decoders')[0]

def save(name,vectors):
    p=Path('oracle',name+'.tsv')
    if mode=='harvest': p.write_text(vectors)
    assert vectors==p.read_text(), name+' Rust results changed'
    stage[name]=dict(vectors=len(vectors.splitlines()),sha256=hashlib.sha256(vectors.encode()).hexdigest())

def literal(data):
    return 'b"'+''.join('\\x%02x'%c for c in data)+'"'

def tests():
    from struct import pack
    data=bytearray()
    for line in Path('oracle/headers.tsv').read_text().splitlines():
        s,w,h=line.split(chr(9))
        b=bytes.fromhex(s)
        data+=pack('<III',len(b),int(w),int(h))+b
    for line in Path('oracle/svg-progress.tsv').read_text().splitlines():
        s,w,h=line.split(chr(9))
        b=s.encode()
        data+=pack('<III',len(b),int(w),int(h))+b
    return """
pub fn test_web_images_decode() -> u32:
	facets fuel
	let data="""+literal(data)+"""
	var i: u32=0
	var n: u32=0
	while i<data.len:
		let size=data.read_u32_le(i)
		let expected=(as_u64(data.read_u32_le(i+4))<<32)|as_u64(data.read_u32_le(i+8))
		i+=12
		n+=1
		if web_img_dims_decode(data.tail(i).take(size))!=expected: return n
		i+=size
	return 0
"""

def plan_source(body,stream=Path('plan/stream.lsrk')):
    latest=max(Path('../../base/snapshot').glob('[0-9]*'))
    files=[Path('vendor/plan',f+'.lsrk') for f in 'types entry reader writer code/layout code/bytecode code/decode code/unsettled'.split()]
    files.extend(Path('vendor/plan/values',f+'.lsrk') for f in 'slots scalar shared values_text value'.split())
    for path in files:
        upstream=Path('../..')/path.relative_to('vendor')
        if path.name=='values_text.lsrk': upstream=upstream.with_name('text.lsrk')
        assert path.read_bytes()==upstream.read_bytes()
    base=Path('vendor/base',latest.name)
    def lower(name):
        src=Path('vendor/contract/lower',name+'.lsrk')
        assert src.read_bytes()==(Path('../..')/src.relative_to('vendor')).read_bytes()
        return src.read_text()
    # Only the reachable helpers of the Contract image checker are needed.
    helpers=part(lower('foundation/bytes'),'const CL_NONE','fn cl_decimal')
    ci=part(lower('assets/bundled'),'fn cl_assets_lower','fn cl_assets_prefix')
    cursor=(base/'cursor.lsrk').read_text().split('\n',1)[1]
    source='\n'.join([*(p.read_text() for p in (base/'text.lsrk',base/'fields.lsrk',
                     base/'digest.lsrk',*files,body,stream)),cursor,helpers,ci,lower('assets/images')])
    return re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),source,flags=re.M)


def stage_k():
    src=work/'webimages.lsrk'
    latest=max(Path('../../base/snapshot').glob('[0-9]*'))
    vendored=sorted(Path('vendor/base').rglob('*.lsrk'))
    assert vendored
    stage['base_modules']={}
    for f in vendored:
        assert f.read_bytes()==(latest/f.name).read_bytes(),f
        stage['base_modules'][f.name]=latest.name
        print(f.name,'matches snapshot',latest.name)
        shutil.copyfile(f,work/f.name)
    stage['base']=latest.name
    print('base snapshot',latest.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    src.write_text('\n'.join(Path(name).read_text() for name in Path('order').read_text().split()))
    declarations=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src.read_text())
    assert len(set(declarations))==len(declarations)
    stage['unique_declarations']=len(declarations)
    stage['sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    for target,flags in [('native',['--emit-abi',work,'--static-lib',work/'libwebimages.a']),
                         ('wasm32',['--target=wasm32','-o',work/'webimages.wasm'])]:
        log=run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=t-a)
    plan=work/'imageplan.lsrk'
    plan.write_text(plan_source(Path('plan/resource.lsrk')))
    log=run(laser,'build',plan,'--release','--lean','--emit-abi',work,'--static-lib',work/'libimageplan.a')
    a,t=map(int,re.search(r'provenance: (\d+)/(\d+)',(work/'imageplan.rs').read_text()).groups())
    stage['plan']=dict(approved=a,residual=t-a,sha256=hashlib.sha256(plan.read_bytes()).hexdigest())
    log=run(laser,'build',plan,'--release','--lean','--target=wasm32','-o',work/'imageplan.wasm')
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    stage['plan_wasm']=dict(approved=a,residual=t-a)
    return src.read_text()

def replay_env():
    # laser test adds -fuse-ld=lld to both native arms. Select the SDK
    # compiler and its default linker on Darwin. Keep all sanitizer flags.
    if sys.platform!='darwin' and not env.get('WEB_IMAGE_SYSTEM_LINKER'):
        return dict(env)
    driver=work/'native-driver'
    driver.mkdir(exist_ok=True)
    shim=driver/'clang'
    shim.write_text(Path('oracle/clang.py').read_text())
    shim.chmod(0o755)
    cc=shutil.which('clang')
    cfg=dict(env)
    if sys.platform=='darwin':
        cfg['SDKROOT']=run('xcrun','--sdk','macosx','--show-sdk-path').strip()
        cc=run('xcrun','--sdk','macosx','--find','clang').strip()
    assert cc
    cfg.update(IMAGE_CLANG=cc,PATH=str(driver)+os.pathsep+env['PATH'])
    stage['native_linker']='system'
    return cfg

def replay(src):
    from fixtures import fixtures, flows, cache
    cases=tests()+fixtures(literal)+flows(literal)+cache(literal)+Path('oracle/state.lsrk').read_text()
    p=work/'replay.lsrk'
    p.write_text(src+cases)
    cfg=replay_env()
    result=json.loads(run(laser,'test',p,'--pilot-fuel','50000000','--json',env=cfg))
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['ok'] and result['passed']==cases.count('pub fn test_')>0
    stage['replay']=result
    print(result,flush=True)
    from fixtures import resources
    cases=resources(literal)
    p=work/'resource_tests.lsrk'
    p.write_text((work/'imageplan.lsrk').read_text()+'\n'+cases)
    test=json.loads(run(laser,'test',p,'--pilot-fuel','50000000','--json',env=cfg))
    assert test['arms']==result['arms'] and test['ok'] and test['passed']==cases.count('pub fn test_')>0
    stage['resource_replay']=test
    print(test,flush=True)
def main():
    global stage
    if mode=='docs':
        from integration import retry_docs, retry_storage
        retry_storage(work,clean)
        return retry_docs(work,clean)
    if mode in ('evidence','differential'):
        from audit_results import assemble
        return assemble(work,mode=='evidence')
    if mode=='seeds':
        from seeds import seeds
        evidence['sha256']=hashlib.sha256('\n'.join(Path(n).read_text() for n in Path('order').read_text().split()).encode()).hexdigest()
        stage=evidence['seeds']=dict(commands=['./check.sh seeds'])
        return seeds(work,stage)
    src=stage_k()
    if mode=='k': return
    if mode in ('linked','full'):
        from integration import run_suites
        stage=evidence['rung3']=dict(commands=[])
        return run_suites(work,run,stage,clean,mode=='full')
    if mode=='replay': return replay(src)
    stage=evidence['rung2']=dict(commands=[])
    evidence['rustc']=run('rustc','--version').strip()
    assert evidence['rustc'].split()[1] in (Path(env['RUST_TREE'])/'rust-toolchain.toml').read_text()
    if mode!='bench':
        from tree import harvest
        if mode=='vectors':
            log=(work/'stock.log').read_text()
            assert 'test result: ok. 3 passed; 0 failed' in log
            for name in ['images_original::web_images_vectors','assets::web_images_flow_vectors','assets::web_images_cache_vectors']:
                assert 'test '+name+' ... ok' in log
            stage['commands'].append('python3 -B oracle/tree.py')
            stage['stock_tests']=3
            save('fixtures',(work/'fixtures.tsv').read_text())
        else:
            save('fixtures',harvest(work,run))
        from generated import generate
        generate(work,run,stage,save)
        save('flow',(work/'flow.tsv').read_text())
        save('depths',(work/'depths.tsv').read_text())
        save('cache',(work/'cache.tsv').read_text())
    from native import compare
    compare(mode,run,work,stage,headers())
    if mode!='bench': replay(src)

if __name__=='__main__':
    try: main()
    except Exception as e:
        evidence['failure']=clean(str(e))
        raise
    finally:
        if mode in ('linked','full','vectors','seeds','harvest'):
            (work/(mode+'.json')).write_text(json.dumps(evidence,indent=2)+'\n')
