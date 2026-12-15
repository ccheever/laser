from adapter.overlay import integrate
import json, os, platform, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
laser = env['LASER']
work = Path(tempfile.mkdtemp(dir=env['TMPDIR']))
mode = (sys.argv[1:] or ['check'])[0]
modules = ['vendor/base/roots','clock','view','post','input','lifecycle']
vectors = Path('oracle/vectors.txt')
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
    files = [Path(m+'.lsrk') for m in modules]
    if replay:
        files.extend([vectors, Path('oracle/requests.lsrk')])
    path = work / ('replay.lsrk' if replay else 'shell.lsrk')
    path.write_text('\n'.join(f.read_text() for f in files))
    return path

def test():
    data = json.loads(run(laser,'test',join(True),'--json',native=True))
    assert data['ok'] and data['passed'] and len(data['arms'])==3, data
    return {k:data[k] for k in ('arms','passed','failed')}

def build():
    data = json.loads(run(laser,'build',join(),'--lean','--release','--emit-abi',work/'abi',
                          '--static-lib',work/'libash.a','--json',native=True))
    assert data['ok'] and data['verification_mode']=='lean4'
    return dict(approved=data['lean_approved'], residual=data['checks_emitted'])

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
                if item['target']['name']=='libm': args += ['--extern','libm='+f]
                if item['target']['name']=='exact_android_shell':
                    args += ['--extern','exact_android_shell='+f]
    return args

def faults():
    source = join(True).read_text()
    tested = 0
    for row in Path('oracle/faults.tsv').read_text().splitlines():
        module, before, after = row.split('\t')
        fragment = Path(module+'.lsrk').read_text()
        assert fragment.count(before)==1, row
        program = work/'mutant.lsrk'
        program.write_text(source.replace(fragment,fragment.replace(before, after)))
        try:
            run(laser,'test',program,'--json',native=True)
        except subprocess.CalledProcessError as exc:
            assert json.loads(exc.stdout)['failed']>0, row
            tested += 1
        else:
            raise ValueError('surviving fault '+row)
    return tested

def main():
    if mode=='replay':
        print(test())
        return
    args = stock()
    lean = build()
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
    inp = (Path(env['RUST_TREE'])/'android/shell/src/input.rs').read_text()
    distance = inp[inp.index('fn units('):inp.index('#[derive',inp.index('fn units('))]
    old = '(p[0] - anchor[0]).hypot(p[1] - anchor[1])'
    assert distance.count(old)==1
    (work/'abi/distance.rs').write_text(distance.replace(old,'libm::hypot(p[0] - anchor[0], p[1] - anchor[1])'))
    run(*args,'oracle/main.rs'  ,'-o',work/'oracle')
    answer = run(work/'oracle')
    if mode=='capture':
        vectors.write_text(answer)
        return
    assert answer == vectors.read_text(), "stock vectors changed"
    result = test()
    wasm = json.loads(run(laser,'build',join(True),'--target=wasm32','--release','--lean',
                          '-o',work/'shell.wasm','--json'))
    assert wasm['ok']
    count = int(run('node','oracle/wasm.js',work/'shell.wasm'))
    assert count == result['passed']
    refused = faults()
    mixed = integrate(work,run)
    evidence = dict(hypot=(work/'abi/math.txt').read_text(),mixed_integration=mixed,mutations_refused=refused,exact3=env['EXACT3_PIN'], compiler=env['LASER_PIN'], host=platform.platform(),
                    rustc=run('rustc','--version').strip(), rung1=lean, rung2=result, wasm=count,
                    commands=records)
    print(evidence)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
