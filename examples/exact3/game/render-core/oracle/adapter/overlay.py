"""Replace the two implementations only in a disposable workspace."""
from pathlib import Path
import hashlib
import os
import re
import shutil

here = Path(__file__).resolve().parent

def rewrite(src, native, default):
    lib = src/'lib.rs'
    lib.write_text(lib.read_text()+f'\nextern crate {native} as rc_native;\n')
    path = src/'schedule.rs'
    s = path.read_text()
    # Keep original definitions, non-exhaustive attributes and doctests.
    s = (s[:s.index('impl PassCamera')] +
         s[s.index('/// What a pass draws into.'):s.index('impl PassTarget')] +
         s[s.index('/// The ordinary tag'):s.index('/// Validates a tile')] +
         s[s.index('/// One pass of a schedule.'):s.index('impl ScheduledPass')])
    assert 'pub fn ' not in s
    path.write_text(s+(here/'schedule.rs').read_text()+
        '\npub const SCHEDULE: [ScheduledPass;1]=[ScheduledPass::from_default(k::'+default+')];\n')
    path = src/'depth_fit.rs'
    s = path.read_text()
    s = s[:s.index('impl DepthTargets')].replace('use crate::schedule::validate_tile_rect;','').replace(
        'pub names:', 'data: [u32;13],\n    pub names:') + s[s.index('/// One tiled depth'):s.index('/// Where [')]
    path.write_text(s+(here/'depth_fit.rs').read_text())
    path = src/'phases.rs'
    s = path.read_text()
    a=s.index('    let mut cameras = [None; crate::gpu::MAX_READS];')
    b=s.index('    let non_tiled = depth.tiled',a)
    s=s[:a]+'''    let mut raw_cameras = [0;68];
    let mut raw_tiles = [0;1345];
    let mut fitted = Fitted {
        targets: &depth, cameras: &mut raw_cameras, tiles: &mut raw_tiles,
    };
    r.slots[slot].producer.fit(&at, &mut fitted);
    let cameras = crate::depth_fit::read_cameras(&raw_cameras);
'''+s[b:]
    # Compose the two depth builder chains in K. The phase's decisions,
    # including clear fault injection and empty-atlas behavior, stay intact.
    chains = [
        ("""ScheduledPass::depth_only()
                    .named(name)
                    .target(PassTarget::Depth(name, depth.sizes[i]))
                    .camera(camera.unwrap())""",
         'ScheduledPass::fitted_pass(name, depth.sizes[i], camera.unwrap(), None, true)'),
        ("""ScheduledPass::depth_only()
                    .named(name)
                    .target(target)
                    .clear(None, emitted == 0 || clear_every_tile)
                    .camera(tile.camera)
                    .tile(tile.rect)""",
         'ScheduledPass::fitted_pass(name, depth.sizes[i], tile.camera, Some(tile.rect), emitted == 0 || clear_every_tile)'),
    ]
    for old, new in chains:
        assert s.count(old)==1
        s=s.replace(old,new)
    assert s.count('tiles.iter().filter(')==1
    path.write_text(s.replace('tiles.iter().filter(', 'crate::depth_fit::read_tiles(&raw_tiles).filter('))

def prepare(run, work, rust, target, laser, trace=False):
    joined = (work/'libjoined.a').is_file()
    module = 'joined' if joined else 'rc'
    binding = work/'joined-abi/joined.rs' if joined else work/'abi/rc.rs'
    if not joined and not (work/'librc.a').exists():
        run(laser,'build','rc.lsrk','--release','--lean','--emit-abi','abi','--static-lib','librc.a')
    digest=hashlib.sha256((work/f'lib{module}.a').read_bytes()).hexdigest()
    if trace:
        import bypass
        binding=bypass.instrument(work,binding)
    # A simultaneous benchmark can have the same archive but different
    # Rust source paths. Give each binding its own crate identity.
    native='rc_ffi_'+hashlib.sha256((str(work)+digest).encode()).hexdigest()[:16]
    deps=target/'rc-ffi'
    deps.mkdir(exist_ok=True)
    rlib=deps/f'lib{native}.rlib'
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',native,
        binding,'-Lnative='+str(work),'-lstatic='+module,'-o',rlib,cwd=rust/'game')
    # The only compile-time result is the original const SCHEDULE.
    (work/'constant.rs').write_text('fn main(){println!("{:?}",k::rc_schedule().unwrap());}\n')
    run('rustc','--edition=2021','--extern','k='+str(rlib),work/'constant.rs','-o',work/'constant',cwd=rust/'game')
    default=run('./constant').strip()
    assert re.fullmatch(r'RcScheduledPass \{[a-z0-9_:, ]+\}',default)
    overlay=work/'overlay'
    overlay.mkdir()
    shutil.copy(rust/'rust-toolchain.toml',overlay)
    shutil.copy(rust/'package.json',overlay)
    for folder in ['game','gpu','apple/world','android/shell']:
        shutil.copytree(rust/folder,overlay/folder,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    rewrite(overlay/'game/render-core/src',native,default)
    if joined:
        shutil.copyfile(here.parents[1]/'storage/oracle/adapter/mirror.rs',
                        overlay/'game/render-core/src/mirror.rs')
        order=overlay/'game/render-core/src/order.rs'
        import runpy
        module=runpy.run_path(str(here.parents[1]/'storage/oracle/prepare.py'))
        order.write_text(module['order_module'](order.read_text()))
        poses=overlay/'game/render-core/src/poses.rs'
        poses.write_text(module['poses_module'](poses.read_text()))
        for group in ('values','keys','spatial','assets','records','producer','device','arrival','sync','passes','frame'):
            script=here.parents[1]/group/'oracle/prepare.py'
            if script.is_file():
                runpy.run_path(str(script))['install'](overlay/'game/render-core/src')
        runpy.run_path(str(here.parents[1]/'producer/oracle/registration.py'))['install'](
            overlay/'game/render-core/src')
        runpy.run_path(str(here.parents[1] / 'producer/oracle/callback_adapter.py'))['install'](overlay/'game/render-core/src')
        runpy.run_path(str(here.parents[1] / 'records/oracle/payload_adapter.py'))['install'](overlay/'game/render-core/src')
        runpy.run_path(str(here.parents[1] / 'sync/oracle/slot_adapter.py'))['install'](overlay/'game/render-core/src')
        runpy.run_path(str(here.parents[1] / 'device/oracle/epoch_adapter.py'))['install'](overlay/'game/render-core/src')
    for crate in ['render-core','2d','post','3d']:
        for path in (rust/'game'/crate/'tests').rglob('*'):
            if path.is_file():
                assert path.read_bytes()==(overlay/path.relative_to(rust)).read_bytes()
    os.environ['RUSTFLAGS']=os.environ.get('RUSTFLAGS','')+' -L'+str(deps)
    os.environ['RUSTDOCFLAGS']=os.environ.get('RUSTDOCFLAGS','')+' -L'+str(deps)
    return overlay,digest

def integrate(run, work, rust, target, laser):
    assert (work/'libjoined.a').exists(), 'production join must precede integration'
    overlay,digest=prepare(run,work,rust,target,laser,trace=True)
    # Isolate Cargo's path-dependency fingerprints from the Rust baseline.
    # Reusing the target directory can leave data::Refusal on its Rust body.
    os.environ['CARGO_TARGET_DIR']=str(work/'adapter-target')
    print('Testing K adapter in',overlay,flush=True)
    log=run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core',
            '-p','exact-game-2d','--','--test-threads=2',cwd=overlay/'game',label='adapter.log')
    results=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
    assert results and 'lit_scheduled::frame_lit_scheduled_merges_depth_and_exposes_target_views ... ok' in log
    assert 'Doc-tests' in log and 'exact_game_2d' in log
    # A missing device can make the pixel check return early. Require a
    # real readback when claiming replay of this file on the native host.
    skipped=[]
    def readback(name, text, expected):
        assert f'test result: ok. {expected} passed' in text
        if 'NOT RUN:' in text:
            assert 'this machine has no usable adapter' in text
            skipped.append(name)
            print('NOT RUN:',name,'has no usable GPU adapter. No replay credit.',flush=True)
            return 0
        assert 'ADAPTER:' in text
        return expected
    baseline=run('cargo','test','--offline','--locked','-p','exact-game-render-core',
                 '--test','suite','post_baseline::','--','--show-output','--test-threads=1',
                 cwd=overlay/'game',label='baseline.log')
    base_count=readback('post_baseline',baseline,3)
    ends=run('cargo','test','--offline','--locked','-p','exact-game-render-core',
             '--test','suite','pose_ends::','--','--show-output','--test-threads=1',
             cwd=overlay/'game',label='pose_ends.log')
    end_count=readback('pose_ends',ends,2)
    # Exercise the real multi-pass builder and Pass::step. Most 2D scenes
    # have no post pipeline. No other post tests are claimed here.
    extra=run('cargo','test','--offline','--locked','-p','exact-game-post','--test','suite',
              'cinematic_post::depth_steps_and_bloom_coexist_with_time_and_validate_in_naga',
              '--','--exact',cwd=overlay/'game',label='steps.log')
    assert 'test result: ok. 1 passed' in extra
    seen = re.findall(r'test lit_scheduled::(\w+) \.\.\. ok',log)
    assert len(seen)==4,seen
    spans=re.findall(r'test order::tests::(\w+) \.\.\. ok',log)
    assert len(spans)==3,spans
    storage_cases={}
    for group,count in [('records::payload_run_tests',8),('consumer_laws',4),('pose_partial',3),('pose_runs',13)]:
        names=re.findall(r'test '+group+r'::([\w:]+) \.\.\. ok',log)
        assert len(names)==count,(group,names)
        storage_cases[group]=names
    # Cargo runs each package's test binaries after its unit tests. Parse
    # those boundaries and the two separately reported doctest programs.
    by_package = {p: {'passed': 0, 'ignored': 0} for p in ['exact_game_render_core','exact_game_2d']}
    owner = None
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            owner = next(p for p in by_package if p in line)
        counts = re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored', line)
        if counts:
            by_package[owner]['passed'] += int(counts[1])
            by_package[owner]['ignored'] += int(counts[2])
    assert sum(row['passed'] for row in by_package.values())==sum(int(x) for x,y in results)
    assert all(row['passed']>0 for row in by_package.values())
    files=['schedule.rs','depth_fit.rs','mirror.rs','order.rs','poses.rs']
    groups={}
    if (here.parents[1]/'values/oracle/prepare.py').exists():
        files+=['view.rs','looks.rs','faults.rs','refusal.rs']
        fallback=run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
                    'fallback_contract::','--','--show-output','--test-threads=1',cwd=overlay/'game',label='fallback.log')
        readback('fallback_contract',fallback,17)
        groups['values']={}
        for key,n in [('view',8),('rig',3),('rig_fixes',1),('fallback_contract',17),('refusal_wire',1)]:
            cases=re.findall(r'test '+key+r'::([\w:]+) \.\.\. ok',log)
            assert len(cases)==n,(key,cases)
            groups['values'][key]=cases
    if (here.parents[1]/'keys/oracle/prepare.py').exists():
        files+=['keys.rs','keyed.rs','snippet.rs','shader.rs']
        groups['keys']={}
        for key,n in [('keys',8),('key_refusals',7),('track_text',7)]:
            cases=re.findall(r'test '+key+r'::([\w:]+)(?: - should panic)? \.\.\. ok',log)
            assert len(cases)==n,(key,cases)
            groups['keys'][key]=cases
        import runpy
        baked=runpy.run_path(str(here.parents[1]/'keys/oracle/baked.py'))
        groups['keys']['baked_probe']=baked['check'](run,work,overlay,laser,log)
    if (here.parents[1]/'spatial/oracle/prepare.py').exists():
        files+=['spatial.rs','spatial/cell.rs','spatial/geometry.rs','spatial/store.rs']
        groups['spatial']={}
        for key in ['spatial::geometry::tests','spatial::edit_tests','records::spatial_store::work_tests',
                    'spatial_bound','spatial_transition']:
            cases=re.findall(r'test '+key+r'::([\w:]+) \.\.\. ok',log)
            assert cases,key
            groups['spatial'][key]=cases
            if key.startswith('spatial_'):
                pixels=run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
                           key+'::','--','--show-output','--test-threads=1',cwd=overlay/'game',label=key+'.log')
                readback(key,pixels,len(cases))
    if (here.parents[1]/'assets/oracle/prepare.py').exists():
        files+=['records/geometry.rs','layers.rs','registrar_samplers.rs']
        groups['assets']={}
        for key in ['asset_geometry','mips','mesh_transfers']:
            cases=re.findall(r'test '+key+r'::([\w:]+)(?: - should panic)? \.\.\. ok',log)
            assert cases,key
            groups['assets'][key]=cases
            pixels=run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
                       key+'::','--','--show-output','--test-threads=1',cwd=overlay/'game',label=key+'.log')
            readback(key,pixels,len(cases))
    if (here.parents[1]/'records/oracle/prepare.py').exists():
        files+=['records.rs','records/seams.rs','clip.rs','counted.rs']
        groups['records']={}
        for key in ['records::tests','renderer::counted_membership','counted::tests','counted','lifetimes','order_pose','scopes3']:
            cases=re.findall(r'test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok',log)
            assert cases,key
            groups['records'][key]=cases
        fixture=work/'counted-pages'
        fixture.mkdir()
        extra=run('env','COUNTED_FIXTURE='+str(fixture),'cargo','test','--offline','--locked','-p','exact-game-render-core',
                  '--test','suite','counted::','--','--ignored','--show-output','--test-threads=1',cwd=overlay/'game',label='counted-extra.log')
        names=re.findall(r'test counted::(\w+) \.\.\. ok',extra)
        assert set(names)==set(re.findall(r'test counted::(\w+) \.\.\. ignored',log))
        assert (fixture/'counted.frame').read_bytes()!=(fixture/'seeded/counted.frame').read_bytes()
        groups['records']['counted_ignored']=names
    if (here.parents[1]/'producer/oracle/prepare.py').exists():
        files+=['adding.rs','producer.rs','producer/registrar.rs','producer/sync.rs','rows.rs','time.rs']
        groups['producer']={}
        for key,n in [('changed_looks',4),('displayed_tick',4),('model_limit',2),('pose_reads',9),('producer_time',8),('refusals',27)]:
            cases=re.findall(r'test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok',log)
            assert len(cases)==n,(key,cases)
            groups['producer'][key]=cases
    if (here.parents[1]/'device/oracle/prepare.py').exists():
        files+=['buffers.rs','gpu.rs','gpu/emit.rs','gpu/msaa.rs','gpu/named.rs','gpu/pipelines.rs','zero_base.rs']
        groups['device']={}
        suite=log.split('Running tests/suite.rs (',1)[1].split('test result:',1)[0]
        for key in ['gpu','frame_buffers','lazy_pipelines','schedule2','zero_base']:
            cases=re.findall(r'test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok',suite)
            assert cases,key
            groups['device'][key]=cases
            if key in ('gpu','frame_buffers','schedule2'):
                pixels=run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
                           key+'::','--','--show-output','--test-threads=1',cwd=overlay/'game',label=key+'.log')
                repeated=re.findall(r'test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok',pixels)
                assert sorted(repeated)==sorted(cases),(key,cases,repeated)
                readback(key,pixels,len(cases))
    if (here.parents[1]/'arrival/oracle/prepare.py').exists():
        files+=['arrival.rs']
        groups['arrival']={}
        for key in ['arrival::tests','shelf_waits','shelf_ready::model','shelf_ready::pictures','shelf_ready::pictures::constructors']:
            cases=re.findall(r'test '+key+r'::([\w:]+)(?: - should panic)? \.\.\. ok',log)
            assert cases,key
            groups['arrival'][key]=cases
        slow=run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
                 'shelf_ready::','--','--ignored','--show-output','--test-threads=1',cwd=overlay/'game',label='shelf-laws.log')
        names=re.findall(r'test shelf_ready::([\w:]+) \.\.\. ok',slow)
        assert names and set(names)==set(re.findall(r'test shelf_ready::([\w:]+) \.\.\. ignored',log))
        groups['arrival']['shelf_ignored']=names
    if (here.parents[1]/'sync/oracle/prepare.py').exists():
        files+=['renderer.rs','renderer/sync.rs','renderer/pose_map.rs','renderer/world.rs']
        groups['sync']={}
        for key in ['marked2','pose_filter','pose_remove_order','notification_cost','restarts',
                    'lifetime_and_unwind','render_lens','told_pose']:
            cases=re.findall(r'test '+key+r'::([\w:]+)(?: - should panic)? \.\.\. ok',log)
            assert cases,key
            groups['sync'][key]=cases
    if (here.parents[1]/'passes/oracle/prepare.py').exists():
        files+=['batch.rs','lit.rs','phases.rs','pixel.rs','post.rs']
        groups['passes']={}
        for key in ['phases::depth_tests','passes','passes::attachments','round3']:
            cases=re.findall(r'test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok',log)
            assert cases,key
            groups['passes'][key]=cases
    if (here.parents[1]/'frame/oracle/prepare.py').exists():
        files+=['frame.rs','frame/plan.rs','frame/report.rs','report.rs','lib.rs']
        tested=groups['frame']={}
        def successes(text):
            return re.findall(r'^test (.+?)(?: - should panic)? \.\.\. ok$',text,re.M)
        def program(name):
            return log.split('Running tests/'+name+'.rs (',1)[1].split('test result:',1)[0]
        suite=successes(program('suite'))
        for key in ['arena','defects','hostless','mesh','round2_mesh']:
            cases=[case for case in suite if case.startswith(key+'::')]
            assert cases,key
            tested[key]=cases
            if key in ('mesh','round2_mesh'):
                # A substring filter for mesh:: also runs round2_mesh::.
                pixels=run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
                           '--','--exact',*cases,'--show-output','--test-threads=1',cwd=overlay/'game',label=key+'.log')
                assert sorted(successes(pixels))==sorted(cases)
                readback(key,pixels,len(cases))
        tested['suite']=[case for case in suite if '::' not in case]
        assert {'every_test_file_is_registered','scheduled_pass_builder_example','draw_builder_example'}<=set(tested['suite'])
        for key in ['steady_alloc','steady_alloc_all']:
            tested[key]=successes(program(key))
            assert tested[key],key
        tested['docs']=successes(log.split('Doc-tests exact_game_render_core',1)[1].split('test result:',1)[0])
        assert tested['docs']
        measures=run('cargo','test','--offline','--locked','--release','-p','exact-game-render-core','--test','measure',
                     '--','--ignored','--show-output','--test-threads=1',cwd=overlay/'game',label='measure.log')
        tested['measure']=successes(measures)
        assert tested['measure'] and set(tested['measure'])==set(re.findall(r'test (\w+) \.\.\. ignored',program('measure')))
        assert 'cell=all,' in measures and 'cell=y/y' in measures,measures[-1000:]
    import bypass
    # 3D lamps are the original caller of FrameData::retained_pair.
    lamps=['clusters::lights_admit_only_a_changed_endpoint',
           'clusters::seeded_readmitting_every_light_exceeds_the_bound']
    cache=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
              '--','--exact',*lamps,'--show-output','--test-threads=1',cwd=overlay/'game',label='lamps.log')
    assert sorted(successes(cache))==sorted(lamps)
    exe,=re.findall(r'Running tests/suite.rs \((.*)\)',cache)
    witnesses=bypass.check(work,overlay,log,exe,lamps[0])
    return dict(files=files,exact_game_3d_selected=lamps,refused_bypasses=witnesses,refused_replacements=sorted(bypass.replacements),group_cases=groups,dependent='exact-game-2d',
                lit_scheduled=seen,post_baseline_readback=base_count,pose_ends_readback=end_count,skipped_readbacks=skipped,order_queries=spans,storage_cases=storage_cases,exact_game_post_selected=1,packages=by_package,
                passed=sum(int(x) for x,y in results),ignored=sum(int(y) for x,y in results),
                programs=len(results),archive_sha256=digest)
