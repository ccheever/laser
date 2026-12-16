"""Build only in scratch. Compare the pinned Rust oracle to immutable vectors."""
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys, tempfile
from pathlib import Path
root = Path.cwd()
oracle = root/'oracle'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = Path(tempfile.mkdtemp(prefix='game3d_', dir=target))
os.environ['TMPDIR'] = str(work)
laser = os.environ['LASER']
mode = (sys.argv[1:] or ['check'])[0]
focus=next((g for g in ('sun','clusters','effects','geometry','visibility','models','maps','sky','atlas','producer','animation','sockets') if mode.startswith(g+'-')),None)
if focus:
    mode=mode[len(focus)+1:]
    sys.path.insert(0,str(root))
    if focus=='producer':
        from producer.oracle import driver
    elif focus=='atlas':
        from atlas.oracle import driver
    elif focus=='sky':
        from sky.oracle import driver
    elif focus=='maps':
        from maps.oracle import driver
    elif focus=='sockets':
        from sockets.oracle import driver
    elif focus=='animation':
        from animation.oracle import driver
    elif focus=='models':
        from models.oracle import driver
    elif focus=='visibility':
        from visibility.oracle import driver
    elif focus=='geometry':
        from geometry.oracle import driver
    elif focus=='sun':
        from sun.oracle import driver
    elif focus=='effects':
        from effects.oracle import driver
    else:
        from clusters.oracle import driver
import groups, seams
tree = Path(os.environ.get('RUST_TREE') or os.environ.get('EXACT3_BASE','rust')).resolve()
src = tree/'game/3d/src'
info = dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
            exact3=os.environ['EXACT3_PIN'], host=platform.platform(), commands=[], rungs={})
print(work, flush=True)
from snapshots import compare
info["base_snapshots"]=compare()

def run(*args, cwd=work, refuse=False, binary=False, merged=False):
    cmd = list(map(str,args))
    short = ' '.join(cmd)
    for a,b in [(laser,'$LASER'),(str(work),'$WORK'),(str(tree),'$RUST_TREE'),
                (str(root),'$CRATE'),(str(target),'$CARGO_TARGET_DIR')]:
        short = short.replace(a,b)
    log = work/f'run{len(info["commands"])}.log'
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT if merged else subprocess.PIPE,
                       timeout=15 if args[0]=='node' else None)
    log.write_bytes(p.stdout+(p.stderr or b''))
    info['commands'].append(dict(command=short, exit=p.returncode))
    if bool(p.returncode) != refuse:
        sys.exit(short[:260]+'\n'+log.read_text(errors='replace')[-2400:])
    if cmd[:2] == [laser, 'test']:
        from test_result import require_complete
        require_complete(p.stdout, [a for a in cmd[2:] if a.endswith('.lsrk')], refuse=refuse)
    return p.stdout if binary else p.stdout.decode()

def harvest():
    info['rustc'] = run('rustc','--version').strip()
    assert info['rustc'].split()[1]=='1.100.1'
    lines=run('cargo','build','--offline','--locked','--release','-p','exact-game-3d',
              '--message-format=json',cwd=tree/'game')
    libs={a['target']['name']:f for a in map(json.loads,lines.splitlines())
          for f in a.get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))}
    flags=['-Ldependency='+d for d in sorted({str(Path(f).parent) for f in libs.values()})]
    for name in ['exact_game_3d','exact_game_core']:
        flags.extend(['--extern',name+'='+libs[name]])
    if focus in (None,'clusters','effects','geometry','visibility','models','maps','sky','atlas','producer','animation','sockets'):
        flags.extend(['--extern','exact_gpu_device='+libs['exact_gpu_device']])
        flags.extend(['--extern','exact_game_asset='+libs['exact_game_asset']])
        flags.extend(['--extern','exact_game_render_core='+libs['exact_game_render_core']])
    if focus in ('animation','sockets'):
        flags.extend(['--extern','exact_game_clips='+libs['exact_game_clips']])
        flags.extend(['--extern','exact_game_clips_indexed='+libs['exact_game_clips_indexed']])
    if focus:
        driver.harvest(run,work,src,flags,mode=='harvest')
        return flags
    if mode=='check':
        ref=(src/'cascade.rs').read_text()
        (work/'original.rs').write_text(ref[ref.index('pub(crate) fn fit('):]+'\nfn original_sweep(_: &mut Vec<u8>) {}\n')
        for name in ['fit.rs','trace.rs']:shutil.copy(root/'sun/oracle'/name,work)
        run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'trace.rs','-o','trace')
    fixture=re.search(r'const SOURCE: &str = .*?;', (src/'text/tests.rs').read_text())[0]
    (work/'fixtures.rs').write_text(f'#[path="{src}/text.rs"] mod text;\n'+fixture+'\n')
    cases=(src/'finishes_tests.rs').read_text()
    m=re.search(r'let m = .*?;\n    assert_eq!',cases,re.S)[0].split('\n    assert_eq!')[0]
    broken=re.search(r'let broken = .*?\n    };',cases,re.S)[0]
    docs=(src/'lib.rs').read_text()
    example=docs.split('/// let leaf = ')[1].split('/// # let _')[0].replace('/// ','')
    with (work/'fixtures.rs').open('a') as fp:
        fp.write(f'#[path="{src}/encode.rs"] mod encode;\n')
        fp.write('fn finish_inputs() -> (Material,Override) {'+m+broken+'(m,broken)}\n')
        fp.write('fn docs() -> [Material;3] { let leaf = '+example+'[leaf,gold,leaf.double_sided(true)]}\n')
    shutil.copy(oracle/'surfaces.rs',work)
    shutil.copy(oracle/'reference.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'reference.rs','-o','reference')
    result=run('./reference',binary=True)
    if mode=='harvest':
        (oracle/'text.hex').write_text(result.hex()+'\n')
    assert bytes.fromhex((oracle/'text.hex').read_text())==result,'Rust oracle drift'
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,oracle/'wire.rs','-o','wire')
    run('./wire')
    for key in ['surface','light','finish','defaults','wire','metadata']:
        raw=(work/(key+'.bin')).read_bytes()
        path=oracle/(key+'.hex')
        if mode=='harvest':
            path.write_text(''.join(raw[i:i+400].hex()+'\n' for i in range(0,len(raw),400)))
        assert bytes.fromhex(path.read_text())==raw, key+' Rust oracle drift'
    return flags

def generated(flags):
    for name in ('generated.rs','wire.rs'): shutil.copy(oracle/name,work)
    fault=(src/'shadow_quality.rs').read_text()
    (work/'fault.rs').write_text(fault[fault.index('pub(crate) fn apply_high_shadow_fault'):fault.index('/// Deterministic CPU')])
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,
        '--extern','k=libg3_native.rlib','generated.rs','-o','generated')
    rows,valid,utf8,missing=map(int,run('./generated').split())
    assert rows>=1_000_000 and 0<valid<rows and utf8>0 and missing>0
    return dict(seed='d6195e33c1f2450b',inputs_per_call=rows,wire_ok=valid,invalid_utf8=utf8,
                missing_anchor=missing,entries=['keep','kept','shader','shader_baked','decode','skip','sun_fault'])

def literal(name,data):
    return 'const '+name+': Slice[u8]=b"'+''.join('\\x%02x'%b for b in data)+'"\n'

def join():
    util=Path('vendor/base/007/text.lsrk').read_text()
    # Lift only the two UTF-8 functions, with their original bodies.
    util=util[util.index('pub fn base_scalar'):util.index('// Case data')].replace('@export_abi\n','')
    digest=Path('vendor/game/data/digest.lsrk').read_text()
    for fn in ['gd_fnv','gd_fnv1a']:
        util+='pub fn '+fn+'('+digest.split('pub fn '+fn+'(',1)[1].split('\n\n',1)[0]+'\n'
    data=Path('vendor/game/data')
    util+=re.search(r'(?m)^const GD_NONE:.*$',(data/'text.lsrk').read_text())[0]+'\n'
    for file,marker in [('types','record GDReader:'),('codec','fn gd_reader('),
            ('codec','fn gd_error('),('codec','fn gd_take('),('codec','fn gd_width('),
            ('codec','pub fn gd_canonical32('),('codec','pub fn gd_canonical64('),
            ('codec','fn gd_read('),('codec','pub fn gd_put(')]:
        text=(data/(file+'.lsrk')).read_text()
        util+=marker+text.split(marker,1)[1].split('\n\n',1)[0]+'\n'
    for file,marker in [('types','record GMV3:'),('vector','pub fn gm_v3_dot(')]:
        text=Path(f'vendor/game/math/{file}.lsrk').read_text()
        util+=marker+text.split(marker,1)[1].split('\n\n',1)[0]+'\n'
    code=util+'\n'+Path('types.lsrk').read_text()
    for path in Path('values/sources.order').read_text().split():
        code+='\n'+re.sub('(?m)^from .*\n','',(Path('values')/path).read_text())
    if not focus: code+='\n'+seams.joined()
    code=groups.compose(code,info,{focus} if focus else None)
    if not focus: info['joined']['shared']=[str(p.relative_to(root)) for p in seams.modules()]
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code)
    assert len(names)==len(set(names)), 'duplicate joined declaration'
    if not focus:
        expected=[row['group'] for row in groups.rows()]
        if info['joined']['groups'] != expected:
            sys.exit(f"missing groups in joined build: {set(expected)-set(info['joined']['groups'])}")
    (work/'g3.lsrk').write_text(code)
    if mode=='build': return code,None
    if focus:
        tests=driver.cases(info,literal)
        (work/'suite.lsrk').write_text(code+'\n'+tests)
        return code,tests
    data=bytes.fromhex((oracle/'text.hex').read_text())
    n=at=0
    while at<len(data):
        at+=108+struct.unpack_from('<I',data,at)[0]
        n+=1
    assert at==len(data) and n>0
    info['vectors']={'text':n}
    tests=literal('G3_TEXT_CASES',data)+(oracle/'text.lsrk').read_text()
    from replay import generate
    tests+='\n'+generate(oracle,info['vectors'],literal)+'\n'+seams.joined(tests=True)
    (work/'suite.lsrk').write_text(code+'\n'+tests)
    return code,tests

def verify():
    stats={}
    for arch in ['native64','wasm32']:
        report=json.loads(run(laser,'verify','g3.lsrk','--lean','--target='+arch,'--json'))
        assert report['ok'] and report['lean_certify_ok'] and report['verification_mode']=='lean4'
        n=report['lean_approved_sites']
        stats[arch]=dict(approved=n,residual=report['lean_total_sites']-n)
    run(laser,'build','g3.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libg3.a')
    run(laser,'build','g3.lsrk','--release','--lean','--target=wasm32','-o','g3.wasm')
    info['rungs'][1]=stats

def wasm(tests):
    names=re.findall(r'(?m)^pub fn (test_g3_\w+)',tests)
    assert names
    names.sort(key=lambda n:n!='test_g3_full_width_cursor')
    run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm',
        '--wasm-ld-arg','-zstack-size=1048576')
    run('node',oracle/'wasm.mjs',*['laser_'+n for n in names])
    if focus=='animation':
        run('node',driver.base/'workload.mjs')
        info['crowd_wasm']=dict(owners=64,matrices_per_owner=128,commands=65,bytes=200704,short_loans=6)
    return len(names)

def replay(code,tests):
    r=json.loads(run(laser,'test','suite.lsrk','--json'))
    assert r['ok'] and r['passed'] and len(r['arms'])==3
    r.pop('elapsed_ms',None)
    r['wasm']=wasm(tests)
    edits=[
        ('dst[as_u32(n)]=10','dst[as_u32(n)]=13'),
        ('if baked: return 0\n\treturn g3_kept','if not baked: return 0\n\treturn g3_kept'),
        ('roughness: 0x3f000000','roughness: 0x3f000001'),
        ('v.mask=v.mask|128','v.mask=v.mask|64'),
        ('gd_fnv1a(b"ModelLook")','gd_fnv1a(b"modelLook")'),
        ('if (over.mask&2)!=0: m.metallic=over.metallic','if (over.mask&2)==0: m.metallic=over.metallic'),
        ('row.read_u32_le(26)','row.read_u32_le(22)'),
        ('bits<=0x3f800000','bits<0x3f800000'),
        ('gm_v3_dot(a: v, b: v)>zero','gm_v3_dot(a: v, b: v)>=zero'),
        ('g3_values_finite(env.base)','g3_values_nonnegative(env.base)'),
        ('(trans<<19)','(trans<<18)'),
        ('slots[31]=m.rim','slots[31]=m.sway'),
        ('word>>24','word>>23'),
        ('name: b"pattern_strength"','name: b"patternStrength"'),
        ('name: b"ModelLook"','name: b"ModelLooks"'),
        ('if v.mask>255','if v.mask>=255'),
        ('at:, kind: 9, bits:', 'at:, kind: 3, bits:'),
        ('if not skip and dst.len<14','if not skip and dst.len<=14'),
        ('status: 1, detail: r.code','status: 1, detail: 1'),
        ('w[0]=w[0]|','w[0]=w[0]&'),
        ('if n>dst.len: return 0\n\tvar w','if n>=dst.len: return 0\n\tvar w'),
    ]
    if focus: edits=driver.mutations
    else: edits+=seams.mutations
    if os.environ.get('G3_BATCHED_FAULTS','1')=='1':
        from faults import exercise as faults
        faults(run,info,work,laser,code,tests,edits,r)
    else:
        for i,(old,new) in enumerate(edits):
            assert code.count(old)==1,(old,code.count(old))
            (work/'bad.lsrk').write_text(code.replace(old,new)+'\n'+tests)
            bad=run(laser,'test','bad.lsrk','--json',refuse=True)
            info['commands'][-1]['mutation']=[old,new]
            assert json.loads(bad)['failed']>0, bad
    info['rungs'][2]=dict(test=r,mutations_refused=len(edits))

if mode in ('shared-replay','shared-check'):
    print(seams.verify(work,run,laser,replay=mode=='shared-replay'))
    shutil.rmtree(work)
    sys.exit()
if mode not in ('build','replay','check','harvest','integrate','bench','development'):
    sys.exit('usage: check.sh [build|replay|harvest|integrate|bench|development]')
if mode=='check' and not focus:
    receipts=groups.checks(run,info)
if mode in ('harvest','check'):
    from schema import audit
    if not focus: info['handoff']=audit(tree,work,run,laser)
    flags=harvest()
code,tests=join()
if mode=='replay':
    wasm(tests)
    shutil.rmtree(work)
    sys.exit()
verify()
if mode=='build':
    for name in ('libg3.a','g3.wasm'):
        if not (work/name).stat().st_size: sys.exit(f'empty build output: {name}')
    print(json.dumps(dict(groups=info['joined']['groups'], lean=info['rungs'][1],
                          commands=info['commands'])))
    sys.exit()
from modules import modules
if not focus:
    info['module_graph']=modules(work,run,laser,code)
    info['seams']=seams.audit()
    info['shared']=seams.verify(work,run,laser)
if mode=='development':
    sys.path.insert(0,str(root))
    from development import compare
    compare(run,work,tree,info)
    sys.exit()
if mode=='bench':
    from bench import measure
    if focus=='sun':
        measure(run,work,driver.base,src,harvest(),'three high-quality shifted cascades')
    elif focus=='clusters':
        measure(run,work,driver.base,src,harvest(),'144384 point and spot illuminance samples')
    elif focus=='geometry':
        measure(run,work,driver.base,src,harvest(),'96 boulders across three subdivision levels')
    else:
        measure(run,work,oracle,src)
    sys.exit()
if mode!='integrate': replay(code,tests)
if focus=='sun' and mode=='check':
    info['rungs'][2]['generated_cameras']=driver.cameras(run,work,flags)
if not focus and mode in ('integrate','check'):
    if str(root) not in sys.path: sys.path.insert(0,str(root))
    from clusters.oracle.driver import grid_reference
    if mode=='integrate': flags=harvest()
    grid_reference(run,work,src,flags,False)
    from adapter.overlay import integrate
    info['rungs'][3]=integrate(run,work,tree)
    if mode=='check':
        info['rungs'][3]['live_fits']=int(run('./trace','sun-trace.bin'))
        info['rungs'][2]['generated']=generated(flags)
        from bypass import exercise
        info['rungs'][3]['early_returns_refused']=exercise(run,work,src,flags)
if mode=='check':
    if not focus:
        for group,raw in receipts.items(): (group/'evidence.json').write_bytes(raw)
    Path(f'{focus}/evidence.json' if focus else 'evidence.json').write_text(json.dumps(info,indent=2)+'\n')
print(info['rungs'])
