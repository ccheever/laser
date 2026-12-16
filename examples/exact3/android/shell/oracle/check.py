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
modules = ['platform','vendor/base/roots','clock','view','post','input','lifecycle','events','boundary','worker','coordination','deferred','handlers','queue','windows','publication','crossing','moves','contacts','planning','activity','storage','session','packets','returns','notices','releases','world','surfaces','history','shutdown','retries','inbox','descriptor','rectangles','targets']
vectors = [Path('oracle/vectors.txt'),Path('oracle/state-vectors.txt')]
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

def without_schema(text):
    return re.sub(r'(?m)^from "schema.lsrk" import .+\n','',text)

def join(replay=False):
    for name in ['fields.lsrk','number.lsrk']:
        (work/name).write_bytes((Path('vendor/base')/name).read_bytes())
    (work/'schema.lsrk').write_bytes(Path('schema.lsrk').read_bytes())
    files = [Path(m+'.lsrk') for m in modules]
    if replay:
        files.extend([*vectors, Path('oracle/requests.lsrk'),Path('oracle/loans.lsrk')])
    path = work / ('replay.lsrk' if replay else 'shell.lsrk')
    joined='\n'.join(f.read_text() for f in files)
    imports=sorted(set(re.findall(r'(?m)^from "schema.lsrk" import (.+)$',joined)))
    joined=without_schema(joined)
    shared=sorted({name.strip() for group in imports for name in group.split(',')})
    joined='from "schema.lsrk" import '+', '.join(shared)+'\n'+joined
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',joined)
    assert len(names)==len(set(names)), 'duplicate declaration'
    path.write_text(joined)
    return path

def selected(program,module):
    # Scope fault runs to the module's own replay groups. The baseline
    # always runs every test, including the wasm replay.
    if module not in ('platform','notices','descriptor'):
        program=program.splitlines()[0]+'\n'+program[program.index('// rust-lang/libm 0.2.16 hypot.rs'):]
    groups = dict(targets='targets',rectangles='rectangles',descriptor='descriptor',inbox='inbox',retries='retries',shutdown='shutdown',history='motion_reply',surfaces='surfaces',world='world',releases='releases',notices='notices',returns='returns',packets='packets',session='session',activity='activity host_calls',storage='storage contacts_state move_rows',worker='worker',coordination='coordination',deferred='deferred latch',handlers='created report',queue='settled',publication='writer offer exchange',planning='planning',contacts='contacts tokens capacity',platform='message diagnostic thermal backoff',moves='links pointer_cases tail',windows='windows stage handoff',crossing='deadlines exchange frame',clock='clock requests', view='view view_loans density', post='post post_misuse haptic inbox_io post_growth',
        input='distance pad input_limits input_private pad_exact_loan', lifecycle='focus lifecycle lifecycle_private seed_loss history history_limits',
        events='events motion_requests moments', boundary='boundary routes registration extents motion_requests')
    wanted = set(groups[module].split())
    # Compile only the transitive callees of these replay groups for
    # each mutation. Keep definitions byte-identical and in source order.
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*')
    bodies = {m[1]:m[0] for m in decl.finditer(program)}
    needed = {'test_ash_'+name for name in wanted}
    assert needed <= bodies.keys(), needed-bodies.keys()
    todo = list(needed)
    while todo:
        for name in re.findall(r'\b(\w+)\b',bodies[todo.pop()]):
            if name in bodies and name not in needed:
                needed.add(name)
                todo.append(name)
    trimmed=decl.sub(lambda m: m[0] if m[1] in needed else '',program)
    header,body=trimmed.split('\n',1)
    names=[n for n in header.split(' import ')[1].split(', ') if re.search(r'\b'+n+r'\b',body)]
    return ('from "schema.lsrk" import '+', '.join(names)+'\n' if names else '')+body

def report(data,program):
    assert data['test_report_version']==2 and data['entry_errors']==0, data
    entry,=data['entries']
    assert Path(entry['path']).resolve()==program.resolve() and entry['status']=='complete',entry
    assert len(entry['tests'])==data['passed']+data['failed']>0
    assert all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert {t['name'] for t in entry['tests']}==set(re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',program.read_text()))
    return data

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
    count = int(run('node','oracle/wasm.js',work/'shell.wasm'))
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
    def available():
        return subprocess.run(['xcrun','--find','metal'],stdout=subprocess.DEVNULL,
                              stderr=subprocess.DEVNULL).returncode==0
    if available():
        return 'selected developer tools'
    # Command Line Tools alone cannot build the game dependent. Preserve
    # any explicit selection and never change the machine's xcode-select.
    if not env.get('DEVELOPER_DIR'):
        apps=subprocess.run(['mdfind',"kMDItemCFBundleIdentifier == 'com.apple.dt.Xcode'"],
                            stdout=subprocess.PIPE,text=True)
        for app in sorted(apps.stdout.splitlines()):
            env['DEVELOPER_DIR']=str(Path(app)/'Contents/Developer')
            if available():
                return 'Xcode discovered for this process'
    raise RuntimeError('Set DEVELOPER_DIR to Xcode with a working xcrun --find metal')

def main():
    if mode=='replay':
        print(test())
        return
    if mode=='sample':
        print(sampled(modules,work,run,False,join(True).read_text(),selected))
        return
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
        metal=metal_toolchain()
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
    sample = sampled(modules,work,run,True,join(True).read_text(),selected)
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
