from audit import sampled
from contracts import public_contract
from audio import configure
from adapter.overlay import integrate, patch_motion
import csv, re, json, os, platform, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
laser = env['LASER']
work = Path(tempfile.mkdtemp(dir=env['TMPDIR']))
mode = (sys.argv[1:] or ['check'])[0]
from replay import modules, vectors, assemble, without_schema, selected, report, wasm_test
records = []

def run(*args, cwd=None, native=False):
    settings = env.copy()
    if native and sys.platform == 'darwin':
        # Apple's linker understands the architecture list in the latest SDK.
        settings['CCC_OVERRIDE_OPTIONS'] = 'x-fuse-ld=lld'
    args = list(map(str,args))
    records.append(' '.join(args).replace(str(work),'$OUT').replace(laser,'$LASER').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'))
    result = subprocess.run(args, cwd=cwd, env=settings, stdout=subprocess.PIPE, text=True)
    if result.returncode and not any('mutant.lsrk' in s for s in args):
        print(result.stdout, file=sys.stderr)
    result.check_returncode()
    return result.stdout

def join(replay=False):
    return assemble(work,replay)

def test():
    program = join(True)
    if len(sys.argv)>2:
        program.write_text(selected(program.read_text(),sys.argv[2]))
    data = json.loads(run(laser,'test',program,'--json',native=True))
    report(data,program)
    assert data['ok'] and data['failed']==0 and data['passed'] and len(data['arms'])==3, data
    return {k:data[k] for k in ('arms','passed','failed')}

def build():
    data = json.loads(run(laser,'build',join(),'--lean','--release','--emit-abi',work/'abi',
                          '--static-lib',work/'libash.a','--json',native=True))
    assert data['ok'] and data['verification_mode']=='lean4'
    return dict(approved=data['lean_approved'], residual=data['lean_total']-data['lean_approved'], emitted=data['checks_emitted'])

def stock():
    tree = Path(env['RUST_TREE']).resolve()
    raw = run('cargo','build','-p','exact-android-shell','--release','--offline','--locked',
              '--message-format=json',cwd=tree/'game')
    raw += run('cargo','build','-p','libm','--release','--offline','--locked','--message-format=json',cwd=tree/'game')
    args = ['rustc','--edition=2021','-O']
    for item in map(json.loads,raw.splitlines()):
        if item['reason']!='compiler-artifact': continue
        for f in item['filenames']:
            if f.endswith(('.rlib','.so','.dylib')):
                args += ['-L','dependency='+str(Path(f).parent)]
                if item['target']['name']=='arc_swap': args += ['--extern','arc_swap='+f]
                if item['target']['name']=='libm': args += ['--extern','libm='+f]
                if item['target']['name']=='exact_android_shell':
                    args += ['--extern','exact_android_shell='+f]
    return args

def faults():
    source = join(True).read_text()
    tested = 0
    for row in Path('oracle/faults.tsv').read_text().splitlines():
        module, before, after = row.split('\t')
        before=before.replace('\\n','\n\t')
        after=after.replace('\\n','\n\t')
        fragment = without_schema(Path(module+'.lsrk').read_text())
        assert source.count(fragment)==1 and fragment.count(before)==1, row
        program = work/'mutant.lsrk'
        mutated=selected(source.replace(fragment,fragment.replace(before, after)),module)
        assert mutated!=selected(source,module), 'fault missing from replay: '+row
        program.write_text(mutated)
        result=wasm_test(program,work)
        if result.returncode==1 and result.stderr.startswith('Failed vector laser_test_ash_'):
            tested+=1
            continue
        # A native comparison also handles arithmetic traps and target differences.
        try:
            run(laser,'test',program,'--json',native=True)
        except subprocess.CalledProcessError as exc:
            assert exc.returncode==1 and report(json.loads(exc.stdout),program)['failed']>0, row
            tested += 1
        else:
            raise ValueError('surviving fault '+row)
    return tested

def replay_all():
    result = test()
    wasm = json.loads(run(laser,'build',join(True),'--target=wasm32','--release','--lean',
                          '-o',work/'shell.wasm','--json'))
    assert wasm['ok']
    count = int(run('node','oracle/wasm.js',work/'shell.wasm',work/'replay.lsrk'))
    assert count == result['passed']
    return result, count

def verify_base():
    snapshots=Path('../../base/snapshot')
    newest=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    checked={}
    for path in sorted(Path('vendor/base').rglob('*')):
        if path.is_file():
            matches=[p for p in newest.rglob(path.name) if p.read_bytes()==path.read_bytes()]
            assert len(matches)==1, f'{path} differs from base {newest.name}'
            checked[str(path)]=newest.name
            print(path, 'matches snapshot', newest.name, flush=True)
    assert checked
    return checked

def verify_coverage():
    tree=Path(env['RUST_TREE'])
    files={str(p.relative_to(tree)):p for p in (tree/'android/shell').rglob('*.rs')}
    with Path('coverage.csv').open() as table:
        rows=list(csv.DictReader(table))
    assert len(rows)==len(files) and {r['rust_path'] for r in rows}==files.keys()
    for row in rows:
        path=files[row['rust_path']]
        assert path.read_bytes().count(b'\n')==int(row['rust_lines']), path
        test='tests' in path.relative_to(tree/'android/shell').parts or path.name=='tests.rs'
        assert (row['kind']=='test')==test and (not test or row['status']!='complete'),path
    return sum(row['kind']=='test' for row in rows)

def metal_toolchain():
    if sys.platform != 'darwin':
        return 'not a Darwin build'
    # Match the two tool invocations and explicit override in gpu/metal/build.rs.
    # --find can return a launcher even when its compiler is missing.
    errors=[]
    def available():
        settings=env.copy()
        tools=env.get('EXACT_METAL_TOOLCHAIN')
        if tools:
            settings['SDKROOT']=env['EXACT_METAL_SDK_MACOSX']
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            src=Path(tmp)/'probe.metal'
            src.write_text('kernel void probe() {}\n')
            for tool,source,target in [('metal',src,src.with_suffix('.air')),
                                       ('metallib',src.with_suffix('.air'),src.with_suffix('.metallib'))]:
                cmd=[str(Path(tools)/tool)] if tools else ['xcrun','--sdk','macosx',tool]
                args=cmd+(['-c'] if tool=='metal' else [])+[str(source),'-o',str(target)]
                try:
                    r=subprocess.run(args,capture_output=True,text=True,env=settings,timeout=60)
                except (OSError,subprocess.TimeoutExpired) as e:
                    errors.append(str(e))
                    return False
                if r.returncode or not target.is_file() or not target.stat().st_size:
                    errors.append(tool+' failed: '+(r.stderr or r.stdout or 'no output').strip())
                    return False
        return True
    if available():
        return 'compiled and linked via '+('EXACT_METAL_TOOLCHAIN' if env.get('EXACT_METAL_TOOLCHAIN') else 'selected developer tools')
    if not env.get('DEVELOPER_DIR') and not env.get('EXACT_METAL_TOOLCHAIN'):
        apps=subprocess.run(['mdfind',"kMDItemCFBundleIdentifier == 'com.apple.dt.Xcode'"],
                            stdout=subprocess.PIPE,text=True)
        for app in sorted(apps.stdout.splitlines()):
            env['DEVELOPER_DIR']=str(Path(app)/'Contents/Developer')
            if available():
                return 'compiled and linked via discovered Xcode'
        env.pop('DEVELOPER_DIR',None)
    raise RuntimeError('A working Metal toolchain is required for exact-game-android. '+' | '.join(errors))

def main():
    if mode=='replay':
        print(test())
        return
    if mode=='sample':
        print(sampled(work))
        return
    if mode in ('check','audit','integrate'):
        metal=metal_toolchain()
        print('Metal preflight',metal,flush=True)
    snapshots = verify_base()
    lean = build()
    if mode=='k':
        result,count=replay_all()
        print(lean, result, 'wasm', count)
        return
    verified = verify_coverage()
    args = stock()
    if mode in ('check','audit','integrate','public'):
        probes=public_contract(work,run,args)
        print('Public adapter checks',probes,flush=True)
        if mode=='public':
            return
    if mode in ('check','audit','integrate'):
        audio=configure(work)
    if mode=='integrate':
        print(integrate(work,run))
        return
    if mode=='bench':
        env['ASH_ABI'] = str(work/'abi')
        run(*args,'oracle/bench.rs','-L',work,'-lstatic=ash','-o',work/'bench')
        print(run(work/'bench'))
        return
    env['ASH_ABI'] = str(work/'abi')
    fixture = (Path(env['RUST_TREE'])/'android/shell/tests/crossing.rs').read_text()
    (work/'abi/raw.rs').write_text(fixture[fixture.index('fn raw('):fixture.index('struct Owner')])
    events = (Path(env['RUST_TREE'])/'android/shell/src/boundary/handlers/tests/events.rs').read_text()
    (work/'abi/event_fixture.rs').write_text(events[events.index('struct Flags('):events.index('impl Motion {')]+events[events.index('#[derive(Clone, Copy)]\nstruct Key'):events.index('fn motion_event(')])
    inp = (Path(env['RUST_TREE'])/'android/shell/src/input.rs').read_text()
    generated = {}
    if mode in ['check','audit','generated']:
        handlers = (Path(env['RUST_TREE'])/'android/shell/src/boundary/handlers.rs').read_text()
        motion = handlers[handlers.index('pub(crate) struct MotionAction'):handlers.index('#[cfg(test)]\nmod tests;')]
        motion = motion.replace('#[cfg(any(test, target_os = "android"))]','')
        (work/'abi/original-motion.rs').write_text(motion)
        (work/'abi/candidate-motion.rs').write_text(patch_motion(motion))
        (work/'abi/motion-input.rs').write_text('#[derive(Debug, PartialEq)]\n'+inp[inp.index('pub(crate) enum MotionInput'):inp.index('// Appends share')])
        run(*args,'oracle/generated.rs','-L',work,'-lstatic=ash','-o',work/'generated')
        generated=json.loads(run(work/'generated'))
        stock_post=Path(env['RUST_TREE']).resolve()/'android/shell/src/post.rs'
        (work/'abi/stock-post.rs').write_text(f'#[path={json.dumps(str(stock_post))}] mod stock;')
        for flag in ['yes','no']:
            run('rustc','--edition=2021','-Cdebug-assertions='+flag,'oracle/post-contract.rs','-L',work,'-lstatic=ash','-o',work/'post-contract')
            run(work/'post-contract')
        if mode=='generated':
            print(generated)
            return
    distance = inp[inp.index('fn units('):inp.index('#[derive',inp.index('fn units('))]
    old = '(p[0] - anchor[0]).hypot(p[1] - anchor[1])'
    assert distance.count(old)==1
    (work/'abi/distance.rs').write_text(distance.replace(old,'libm::hypot(p[0] - anchor[0], p[1] - anchor[1])'))
    boundary = (Path(env['RUST_TREE'])/'android/shell/src/boundary.rs').read_text()
    routes = re.findall(r'",\s+(\w+\([^\n;]*\));',boundary)
    assert routes and len(routes)==len(re.findall(r'\bnative\w+, "', boundary))
    (work/'abi/routes.txt').write_text(''.join(r+'\\x00' for r in routes))
    (work/'abi/class.txt').write_text(re.search(r'jni_str!\("([^"]+)"',boundary)[1])
    run(*args,'oracle/main.rs'   ,'-o',work/'oracle')
    answer = run(work/'oracle')
    diag = (Path(env['RUST_TREE'])/'android/shell/src/crossing/diagnostics.rs').read_text()
    (work/'abi/diagnostic.rs').write_text(diag[diag.index('pub(crate) enum Diagnostic'):diag.index('#[derive(Debug)]')])
    run('rustc','--edition=2021','--cfg','test','oracle/platform.rs','-o',work/'messages')
    answer += run(work/'messages')
    run(*args,'oracle/publication.rs','-o',work/'publication')
    answer += run(work/'publication')
    from activity import capture
    answer += capture(Path(env['RUST_TREE'])/'android/shell/src',work,run,args)
    if mode=='capture':
        cut = answer.index('pub fn test_ash_windows()')
        (work/vectors[0].name).write_text(answer[:cut])
        (work/vectors[1].name).write_text(answer[cut:])
        print('Captured Rust vectors in', work)
        return
    assert answer == ''.join(f.read_text() for f in vectors), "stock vectors changed"
    result, count = replay_all()
    if mode=='wasm':
        print(result, lean, count)
        return
    refused = faults()
    print('Directed faults refused',refused,flush=True)
    sample = sampled(work)
    mixed = integrate(work,run)
    evidence = dict(metal=metal,audio_link=audio,public_contract=probes,generated=generated,kmutate_sample=sample,crate_rung3=False,vector_groups=answer.count('pub fn test_ash_'),hypot=(work/'abi/math.txt').read_text(),mixed_integration=mixed,mutations_refused=refused,exact3=env['EXACT3_PIN'], compiler=env.get('K_PIN') or env['LASER_PIN'], host=platform.platform(),
                    rustc=run('rustc','--version').strip(), rung1=lean, rung2=result, wasm=count,
                    commands=records)
    print({k:v for k,v in evidence.items() if k!='commands'})
    evidence['post_contract']=['debug assertions enabled','debug assertions disabled']
    evidence['test_files_verified']=verified
    evidence['base_snapshots']=snapshots
    output=work/'evidence.json'
    output.write_text(json.dumps(evidence,indent=2)+'\n')
    print('Evidence written to',output)

if __name__=='__main__': main()
