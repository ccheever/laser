"""Build the pinned oracle and replay raw u32 words. All products stay in scratch."""
import json
import os
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from test_report import OPTIONS, validate as check_report
import platform
import re
import shutil
import subprocess

root = Path.cwd()
oracle = root / 'oracle/schedule'
sys.path.insert(0,str(root/'oracle/adapter'))
from overlay import integrate, prepare
work = Path(sys.argv[1])
rust = Path(os.environ.get('RUST_TREE','rust')).resolve()
game = rust / 'game'
target = Path(os.environ['CARGO_TARGET_DIR'])
laser = os.environ['LASER']
def pin(name, default):
    if default: return default
    if 'KPORT' in os.environ:
        path = Path(os.environ['KPORT'])/name
        if path.exists():
            return path.read_text().strip()
    return default

evidence = dict(exact3=pin('exact3-pin',os.environ.get('EXACT3_PIN')),
                compiler=pin('compiler-pin',os.environ.get('K_PIN') or os.environ.get('LASER_PIN')),
                host=platform.platform(), commands=[], rungs={})
def run(*cmd, cwd=work, fail=False, label=None):
    argv = list(map(str,cmd))
    p = subprocess.run(argv, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    log = label or f'log{len(evidence["commands"])}'
    (work/log).write_text(p.stdout)
    short = ' '.join(argv).replace(str(work),'$work').replace(str(target),'$CARGO_TARGET_DIR').replace(str(rust),'$RUST_TREE').replace(str(root),'$crate').replace(laser,'$LASER')
    evidence['commands'].append(dict(command=short,exit=p.returncode,log=log))
    if bool(p.returncode) != fail:
        sys.exit(short+'\n'+p.stdout[-2500:])
    return p.stdout

def harvest():
    global libs,devlib,corelib
    report = run('cargo','build','--message-format=json','--offline','--locked','--release','-p','exact-game-render-core',cwd=game)
    libs = {str(Path(f).parent) for row in report.splitlines() if row.startswith('{')
            for f in json.loads(row).get('filenames',[])}
    corelib = next(f for row in report.splitlines() if row.startswith('{')
        for f in json.loads(row).get('filenames',[]) if 'libexact_game_core-' in f and f.endswith('.rlib'))
    devlib = next(f for row in report.splitlines() if row.startswith('{')
        for f in json.loads(row).get('filenames',[]) if 'libexact_gpu_device-' in f and f.endswith('.rlib'))
    test = (game/'render-core/tests/suite.rs').read_text()
    expr = test.split('fn scheduled_pass_builder_example() {')[1].split('let pass = ')[1].split(';')[0]
    (work/'suite_example.rs').write_text('fn suite_example() -> ScheduledPass { '+expr+' }\n')
    shutil.copy(oracle/'reference.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *['-Ldependency='+p for p in sorted(libs)],'--extern',
        'exact_game_render_core='+str(target/'release/libexact_game_render_core.rlib'),
        work/'reference.rs','-o',work/'reference',cwd=game)
    return run('./reference')

def internal():
    import collections
    shutil.copy(oracle/'private.rs',work)
    shutil.copy(oracle/'depth.rs',work)
    fixtures = (game/'render-core/tests/lit_scheduled.rs').read_text()
    source = ''.join(f'#[path="{game}/render-core/src/{m}.rs"] mod {m};\n' for m in ['schedule','depth_fit'])
    for const in ['SHADOW_SIZE','SCENE_SIZE','SHADOW_MATRIX','JITTERED_MATRIX']:
        source += re.search('const '+const+r': .*? = .*?;',fixtures,re.S).group()+'\n'
    (work/'modules.rs').write_text(source)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *['-Ldependency='+p for p in sorted(libs)],'--extern',
        'exact_game_render_core='+str(target/'release/libexact_game_render_core.rlib'),
        '--extern','exact_gpu_device='+str(devlib),'--extern','exact_game_core='+str(corelib),
        work/'private.rs','-o',work/'private',cwd=game)
    vectors = collections.defaultdict(list)
    for row in run('./private').splitlines():
        label,words = row.split(' ',1)
        vectors[label].append(words)
    return {key:'\n'.join(rows)+'\n' for key,rows in vectors.items()}

def bench(kind):
    import random
    import statistics as stats
    if not (work/'librc.a').exists():
        run(laser,'build','rc.lsrk','--release','--lean','--emit-abi','abi','--static-lib','librc.a')
    shutil.copy(oracle/'bench.rs',work)
    shutil.copy(oracle/'geometry_bench.rs',work)
    shutil.copy(oracle/'fit_bench.rs',work)
    flags = [] if kind=='defaults' else ['--cfg',kind+'_bench','--extern','exact_gpu_device='+str(devlib),'--extern','exact_game_core='+str(corelib)]
    file = 'bench.rs' if kind=='defaults' else 'private.rs'
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *['-Ldependency='+p for p in sorted(libs)],'--extern',
        'exact_game_render_core='+str(target/'release/libexact_game_render_core.rlib'),
        *flags,work/file,'-Lnative='+str(work),'-lstatic=rc','-o',work/'bench',cwd=game)
    results = run('./bench',label=kind+'.csv')
    print(results)
    rows = [list(map(int,r.split(','))) for r in results.splitlines()[2:]]
    rng = random.Random(401)
    for a,b in [(4,2),(4,3),(5,2)]:
        change = [100*(r[a]/r[b]-1) for r in rows]
        boot = sorted(stats.median(rng.choices(change,k=len(rows))) for _ in range(10000))
        print(a,b,'paired median %',stats.median(change),'95% CI',boot[250],boot[9750])

def compile_frame(workspace, output, harness=oracle/'frame_bench.rs'):
    # Never reuse a shipping path-dependency fingerprint in the overlay.
    # The K binding and the exact-game-data receipt code must agree.
    build = target if workspace==rust else work/'frame-target'
    report = run('cargo','build','--offline','--locked','--release','--message-format=json',
                 '--target-dir', build, '-p','exact-game-render-core',cwd=workspace/'game')
    deps = {}
    for row in report.splitlines():
        if not row.startswith('{'): continue
        item = json.loads(row)
        for path in item.get('filenames',[]):
            if path.endswith(('.rlib','.dylib','.so')):
                deps[item['target']['name']]=path
    flags = ['-Ldependency='+p for p in sorted({str(Path(v).parent) for v in deps.values()})]
    for name in ['exact_game_core','exact_gpu_device','exact_game_render_core']:
        flags += ['--extern', name+'='+deps[name]]
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *flags,'-L'+str(target/'rc-ffi'),'-L'+str(work),harness,'-o',work/output,cwd=workspace/'game')

def frame_bench():
    compile_frame(rust,'ship')
    overlay,digest = prepare(run,work,rust,target,laser)
    compile_frame(overlay,'integrated')
    compare_frames('ship','integrated')
    harness=work/'timed_frame.rs'
    template=(oracle/'frame_bench.rs').read_text()
    assert template.count('r.name("shadowed");')==1
    harness.write_text(template.replace('r.name("shadowed");','r.name("shadowed"); r.displayed_tick();'))
    # Preserve the baseline flags on the stock tree. prepare adds a search
    # path for the overlay, which would otherwise trigger a second build.
    flags = os.environ['RUSTFLAGS']
    try:
        os.environ['RUSTFLAGS']=flags.removesuffix(' -L'+str(target/'rc-ffi'))
        compile_frame(rust,'ship_timed',harness)
    finally:
        os.environ['RUSTFLAGS']=flags
    compile_frame(overlay,'integrated_timed',harness)
    print('Displayed tick enabled')
    compare_frames('ship_timed','integrated_timed')
    import interfaces
    args=(work,rust,overlay,target,compile_frame,compare_frames)
    interfaces.compile_pair(*args,'deadline',interfaces.deadline(template))
    interfaces.compile_pair(*args,'payload',interfaces.payload(rust))
    interfaces.compile_pair(*args,'device',interfaces.device())
    interfaces.compile_pair(*args,'zero',interfaces.zero(rust))
    interfaces.compile_pair(*args,'buffers',interfaces.buffers(rust))
    interfaces.compile_pair(*args,'msaa',interfaces.msaa(rust))
    interfaces.compile_pair(*args,'named',interfaces.named(rust))
    interfaces.compile_pair(*args,'lazy',interfaces.lazy(rust))
    interfaces.compile_pair(*args,'allocation',interfaces.allocation(rust))
    interfaces.compile_pair(*args,'hints',interfaces.hints(rust))
    from delivery import compare
    compare(run, compile_frame, oracle, work, overlay)


def compare_frames(shipping, integrated):
    import statistics
    import random
    expected = None
    samples = []
    print('round,first,shipping_ns,integrated_ns,control_ns,digest,checksum,bytes,rust_rss,k_rss,control_rss')
    for i in range(24):
        times, rss = [0]*3,[0]*3
        for j in range(3):
            a=(i+j)%3
            exe=integrated if a==1 else shipping
            with (work/'sample').open('w') as log:
                p=subprocess.Popen([str(work/exe)],stdout=log,cwd=work)
                _,status,resources=os.wait4(p.pid,0)
                p.returncode=os.waitstatus_to_exitcode(status)
            if p.returncode: sys.exit(exe+' benchmark failed')
            elapsed,*result=(work/'sample').read_text().split()
            if expected is None: expected=result
            assert result==expected
            times[a]=int(elapsed)
            rss[a]=resources.ru_maxrss
        if i>=3:
            samples.append(times)
            print(i-3,i%3,*times,*expected,*rss,sep=',')
    rng = random.Random(401)
    for col in (1,2):
        change = [100*(r[col]/r[0]-1) for r in samples]
        boot=sorted(statistics.median(rng.choices(change,k=len(samples))) for _ in range(10000))
        print(col,'vs shipping paired median %',statistics.median(change),'95% CI',boot[250],boot[9750])

def check():
    schema = (root/'types.lsrk').read_text()
    shutil.copy(root/'types.lsrk',work)
    src = schema
    for path in ['builders.lsrk','projection.lsrk','depth_fit.lsrk']:
        shutil.copy(root/'schedule'/path,work)
        run(laser,'build',path,'--lean','--release','--emit-abi',path+'.abi','--static-lib',path+'.a')
        src += '\n'+re.sub('^from .*','',(work/path).read_text(),flags=re.M)
    (work/'rc.lsrk').write_text(src)
    if sys.argv[2]=='build':
        run(laser,'build','rc.lsrk','--release','--lean','--emit-abi','abi','--static-lib','librc.a')
        run(laser,'build','rc.lsrk','--release','--lean','--target=wasm32','-o','rc.wasm')
        return
    if sys.argv[2]=='profile':
        from call_counts import profile
        return profile(run, work, rust, target, laser, prepare, compile_frame, oracle)
    if sys.argv[2] not in ('check','bench'): sys.exit('expected check, build, profile or bench')
    assert evidence['exact3'] and evidence['compiler'], 'set EXACT3_PIN and LASER_PIN outside the lane'
    evidence['rustc']=run('rustc','--version',cwd=game).strip()
    assert evidence['rustc'].startswith('rustc 1.100.1 ')
    data = harvest()
    assert data == (oracle/'defaults.txt').read_text(), 'Rust vectors changed'
    if sys.argv[2]=='bench':
        internal()
        bench('defaults')
        bench('projection')
        bench('fit')
        return frame_bench()
    fields = schema.split('pub record RcScheduledPass:\n')[1].split('\n\n')[0].splitlines()
    checks = ['fn rc_matches(p: RcScheduledPass, expected: Slice[u8]) -> bool:', '\tfacets no_gc']
    for i,line in enumerate(fields):
        name, ty = line.strip().split(': ')
        value = 'p.'+name if ty=='u32' else 'as_u32(p.'+name+')'
        checks.append(f'\tif {value}!=expected.read_u32_le({4*i}): return false')
    checks.append('\treturn true\n')
    tests = src+'\n'+'\n'.join(checks)+(oracle/'replay.lsrk').read_text()
    vectors = dict(default=data,**internal())
    for label,rows in vectors.items():
        assert rows==(oracle/('defaults.txt' if label=='default' else label+'.txt')).read_text(),label
        raw = b''.join(int(v).to_bytes(4,'little') for v in rows.split())
        literal = ''.join('\\x%02x'%x for x in raw)
        if label=='published': continue
        if label=='fit':
            raw = b''.join(int(v).to_bytes(4,'little') for v in vectors['published'].split())
            literal = 'v: b"'+literal+'", published: b"'+''.join('\\x%02x'%x for x in raw)+'"'
        else:
            literal = 'b"'+literal+'"'
        tests += f'\npub fn test_rc_{label}() -> bool:\n\tfacets no_gc, fuel\n\treturn rc_replay_{label}({literal})\n'
    (work/'tests.lsrk').write_text(tests)
    lean = json.loads(run(laser,'verify','rc.lsrk','--lean','--json'))
    assert lean['ok'] and lean['lean_certify_ok']
    evidence['rungs'][1] = {k:lean[k] for k in ('verified_fns','lean_total_sites','lean_approved_sites')}
    evidence['native_tests']=check_report(run(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
    evidence['rungs'][1]['residual_sites']=len(lean['lean_residuals'])
    run(laser,'build','rc.lsrk','--release','--lean','--target=wasm32','-o','rc.wasm')
    run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    evidence['wasm_tests'] = int(run('node',oracle/'wasm.js'))
    edits = [('color','alpha: 1065353216','alpha: 0'),('depth','p.name=2','p.name=1'),
             ('clear','p.clear_depth=depth','p.clear_depth=present'),('reads','p.reads=first','p.reads=count')]
    edits += [
        ('schedule','return rc_scheduled_pass_color()', 'return rc_scheduled_pass_depth_only()'),
        ('named','p.name=name','p.name=1'),
        ('matrix','p.matrix=matrix','p.matrix=1'),
        ('screen','p.camera=2','p.camera=0'),
        ('target','p.width=target.width','p.width=0'),
        ('color_only','p.color_only=1','p.color_only=0'),
        ('shared_depth','p.clear_depth=0','p.clear_depth=1'),
        ('encoded','p.encoded_only=1','p.encoded_only=0'),
        ('tile','p.y=rect.y','p.y=rect.x'),
        ('clear_only','p.clear_only=1','p.clear_only=0'),
        ('effect','p.pipeline=1','p.pipeline=2'),
        ('step','pipeline>4294967293','pipeline>=4294967293'),
        ('precedence','if p.pipeline==0: return 1','if p.pipeline==0: return 2'),
        ('ordinal','return as_i64(ordinal)','return 0'),
        ('selection','if pipeline<2: return -1','if pipeline<=2: return -1'),
        ('resolve','return as_i64(screen)','return as_i64(view)'),
        ('extent','if target.tag==0: return RcExtent','if target.tag==1: return RcExtent'),
        ('format','if tag==3: return linear','if tag==2: return linear'),
        ('bounds','w<=width-x','w<width-x'),
        ('zero','if w==0 or h==0','if w==0 and h==0'),
        ('finite','bits>0 and bits<0x7f800000','bits>0 and bits<0x7fffffff'),
        ('screen_y','(-two)/h','two/h'),
        ('depth_scale','half/RC_SCREEN_DEPTH','two/RC_SCREEN_DEPTH'),
        ('refuse','if words.len<16: return 1','if words.len<16: return 0'),
    ]
    edits += [
        ('declared_limit','if names>4:', 'if names>=4:'),
        ('declared_size','specs[at]==0 or specs[at+1]==0', 'specs[at]==0 and specs[at+1]==0'),
        ('suffix','if flag<tiled:', 'if flag>tiled:'),
        ('zero_fill','var value: u32=0', 'var value: u32=1'),
        ('camera','cameras[at+1+i]=matrix[i]', 'cameras[at+1+i]=matrix[0]'),
        ('mode','declared[row+3]!=0','declared[row+3]==0'),
        ('tile_target','declared[spec+2]!=1','declared[spec+2]==1'),
        ('tile_count','if count>=64:', 'if count>=63:'),
        ('tile_bounds','h: rect.height): return 7','h: rect.height): return 6'),
        ('tile_matrix','tiles[at+5+i]=matrix[i]', 'tiles[at+5+i]=matrix[0]'),
        ('publish','tiles[0]=count+1','tiles[0]=count'),
        ('short','if declared.len<13: return 3\n\tfor j', 'if declared.len<13: return 1\n\tfor j'),
    ]
    edits += [
        ('short_camera','if declared.len<13: return 3\n\tif n>=4', 'if declared.len<13: return 2\n\tif n>=4'),
        ('bad_flag','specs[at+2]>1','specs[at+2]>2'),
        ('bad_depth','present>1 or depth>1','present>1 or depth>2'),
        ('bad_shape','if specs.len!=names*3: return 1','if specs.len!=names*3: return 2'),
        ('short_row','if declared.len<13 or tiles.len==0: return 3','if declared.len<13 or tiles.len==0: return 4'),
        ('capacity','cameras.len<at+17','cameras.len<=at+17'),
        ('matrix_count','matrix.len!=16 or tiles.len<at+21: return 3','matrix.len!=16 or tiles.len<at+21: return 4'),
        ('bad_tag','if target.tag>3: return false\n\tp.target=', 'if target.tag>4: return false\n\tp.target='),
        ('bad_source','if target.tag>3: return false\n\tp.has_depth_from=', 'if target.tag>4: return false\n\tp.has_depth_from='),
        ('reads_count','p.read_count=count','p.read_count=first'),
    ]
    edits += [
        ('fitted_clear','if clear: depth=1','if clear: depth=0'),
        ('fitted_rect','if tiled:', 'if not tiled:'),
        ('fitted_target','RcPassTarget(tag: 1, name:, width:, height:)', 'RcPassTarget(tag: 2, name:, width:, height:)'),
        ('fitted_camera','let moved=rc_scheduled_pass_camera(edit p:, matrix:)', 'let moved=rc_scheduled_pass_camera(edit p:, matrix: 0)'),
    ]
    for name,old,new in edits:
        assert src.count(old)==1
        (work/'mutant.lsrk').write_text(tests.replace(old,new,1))
        check_report(run(laser,'test','mutant.lsrk',*OPTIONS,fail=True,label=name),'mutant.lsrk',mutation=True)
    evidence['rungs'][2] = dict(cases={k:len(v.splitlines()) for k,v in vectors.items()},arms=3,mutations=len(edits))
    evidence['rungs'][3] = integrate(run,work,rust,target,laser)
    (work/'schedule.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(evidence['rungs'])

if __name__ == '__main__':
    check()
