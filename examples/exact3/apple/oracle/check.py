"""Run from the crate directory. All generated inputs and builds stay in scratch."""
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
tree = work / 'exact'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
record = {'host': platform.platform(), 'compiler': os.environ['K_PIN'],
          'rust_pin': os.environ['EXACT3_PIN'], 'commands': []}

def run(args, cwd=work, fail=False, rung=0):
    args = list(map(str, args))
    env = os.environ.copy()
    if args[0] == laser and sys.platform == 'darwin' and args[1] == 'test':
        env['CCC_OVERRIDE_OPTIONS'] = 'x-fuse-ld=lld'
        record['test_linker'] = 'Apple ld via CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld'
    p = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = p.stdout
    cmd = ' '.join(args).replace(laser, '$LASER').replace(str(work), '$TMPDIR').replace(str(root), '.').replace(os.environ['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR')
    row = {'command': cmd, 'rung': rung, 'exit': p.returncode}
    record['commands'].append(row)
    print(cmd, p.returncode, flush=True)
    if (p.returncode == 0) == fail:
        print(log[-4500:])
        raise RuntimeError(cmd)
    return log

def prepare():
    source = Path(os.environ['RUST_TREE']).resolve()
    if not (tree / '.ready').exists():
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(source, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
        (tree / '.ready').write_text(record['rust_pin'])
    assert (tree / '.ready').read_text() == record['rust_pin']
    for name in ['src/links.rs','src/revision.rs','src/accessibility.rs','src/identifiers.rs','link_table.rs']:
        if (source/'apple'/name).read_bytes() != (tree/'apple'/name).read_bytes():
            shutil.copyfile(source/'apple'/name, tree/'apple'/name)
    examples = tree/'apple/examples'
    examples.mkdir(exist_ok=True)
    if not (examples/'apple_vectors.rs').exists() or (root/'oracle/vectors.rs').read_bytes() != (examples/'apple_vectors.rs').read_bytes():
        shutil.copyfile(root/'oracle/vectors.rs', examples/'apple_vectors.rs')

def oracle():
    prepare()
    run(['cargo','build','--locked','--offline','-p','exact-apple-session','--example','apple_vectors'], tree)
    data = run([Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/apple_vectors'],tree)
    path = root/'oracle/vectors.txt'
    if mode == 'refresh':
        path.write_text(data)
    if data != path.read_text():
        raise RuntimeError('Rust vectors differ from the committed vectors')
    return data

def replay(data):
    tests = []
    for i, line in enumerate(data.splitlines()):
        kind, selector, before, after = line.split()
        assert kind == 'access'
        tests.append(f'pub fn test_apple_{i}() -> bool:\n\treturn apple_accessibility({before})=={after}\n')
    return '\n'.join(tests)

def bench():
    prepare()
    # Cargo reports artifacts even for a warm build. Its library layout is toolchain-specific.
    p = subprocess.run(['cargo','build','--release','--offline','--locked','-p',
                        'exact-apple-session','--lib','--message-format=json'],cwd=tree,
                       stdout=subprocess.PIPE,text=True,check=True)
    artifacts = [json.loads(line) for line in p.stdout.splitlines()]
    dirs = set()
    for row in artifacts:
        if row['reason']!='compiler-artifact': continue
        for name in row['filenames']:
            if name.endswith(('.rlib','.so','.dylib')):
                dirs.add(str(Path(name).parent))
                if row['target']['name']=='exact_apple_session':
                    lib=name
    args = ['rustc','--edition=2021','-O',root/'oracle/bench.rs','-o',work/'bench',
            '--extern','exact_apple_session='+lib,'-L','native='+str(work)]
    for directory in sorted(dirs):
        args.extend(['-L','dependency='+directory])
    subprocess.run(args,cwd=work,check=True)
    subprocess.run([work/'bench'],cwd=work,check=True)

def main():
    src = (root/'accessibility.lsrk').read_text()
    path = work/'apple.lsrk'
    path.write_text(src)
    build = run([laser,'build',path,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'libapple.a','--json'],rung=1)
    info = json.loads(build)
    assert info['verification_mode']=='lean4' and info['ok']
    record['lean'] = {'approved':info['lean_approved'],'residual':info['portable_k']['residual_sites']}
    if mode == 'build': return
    if mode == 'bench': return bench()
    record['rustc'] = run(['rustc','--version']).strip()
    data = oracle()
    tests = replay(data)
    path.write_text(src+'\n'+tests)
    result = run([laser,'test',path,'--json'],rung=2)
    result = json.loads(result)
    assert result['ok'] and result['passed'] == len(data.splitlines())
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    record['replay'] = result
    record['vectors'] = len(data.splitlines())
    path.write_text(src.replace('flags | 2','flags | 4')+'\n'+tests)
    mutation = run([laser,'test',path,'--json'],fail=True,rung=2)
    assert json.loads(mutation)['failed'] > 0
    record['mutations_refused'] = 1
    (root/'evidence.json').write_text(json.dumps(record,indent=2)+'\n')

if __name__ == '__main__':
    main()
