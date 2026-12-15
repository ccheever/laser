import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
result = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
stage = result['rung1'] = dict(commands=[])


def clean(s):
    for key in ('LASER', 'TMPDIR', 'CARGO_TARGET_DIR', 'RUST_TREE', 'HOME'):
        if key in env:
            s = s.replace(env[key], '$'+key)
    return s


def run(*args, fail=False, **kwargs):
    label = clean(shlex.join(list(map(str, args))))
    print(label, flush=True)
    stage['commands'].append(label)
    # Older LLVM linkers cannot parse the arm64e.x1 stanza of SDK 27.
    if args[:2] == (laser, 'test') and sys.platform == 'darwin' and not env.get('SDKROOT'):
        sdk = Path('/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk')
        if sdk.is_dir():
            kwargs['env'] = dict(env, SDKROOT=str(sdk))
    p = subprocess.run(args, capture_output=True, text=True, **kwargs)
    if bool(p.returncode) != fail:
        raise RuntimeError(clean(p.stdout[-3000:]+p.stderr[-3000:]))
    return p.stdout


def stock():
    tree = Path(env['RUST_TREE'])
    result['rustc'] = run('rustc', '--version').strip()
    assert result['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    source = (tree/'web/src/static_pages.rs').read_text()
    fn = source[source.index('pub(crate) fn valid_root'):source.index('/// Format the')]
    part = work/'valid.rs'
    part.write_text(fn)
    env['VALID_ROOT'] = str(part)
    run('rustc', '--edition=2021', '-O', 'oracle/root.rs', '-o', work/'root')
    vectors = run(work/'root', tree/'web/tests/root.rs')
    path = Path('oracle/root.tsv')
    if mode == 'harvest':
        path.write_text(vectors)
    assert path.read_text() == vectors


def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'


def cases():
    lines = Path('oracle/root.tsv').read_text().splitlines()
    tests = []
    for start in range(0,len(lines),20):
        tests.append(f'pub fn test_web_pages_id_{start}() -> bool:')
        for row in lines[start:start+20]:
            buf, ok = row.split(' ')
            tests.append(f'\tif web_pages_valid_root({literal(bytes.fromhex(buf))})!={ok}: return false')
        tests.append('\treturn true')
    stage['roots'] = len(lines)
    return '\n'.join(tests)


def build(src):
    for target in ['native64','wasm32']:
        info = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert info['ok'] and info['lean_certify_ok'] and info['verification_mode']=='lean4'
        opts = ['--emit-abi',work,'--static-lib',work/'libpages.a']
        if target=='wasm32':
            opts = ['--target=wasm32','-o',work/'pages.wasm']
        log = run(laser,'build',src,'--release','--lean',*opts)
        a,n = info['lean_approved_sites'], info['lean_total_sites']
        stage[target] = dict(approved=a, residual=n-a)


def main():
    global stage
    from stage import stage_k
    text = stage_k(work)
    src = work/'pages.lsrk'
    src.write_text(text)
    stage['sha256'] = hashlib.sha256(text.encode()).hexdigest()
    if mode!='replay':
        build(src)
    if mode=='build':
        Path(work/'build.json').write_text(json.dumps(result))
        return
    stage = result['rung2'] = dict(commands=[])
    if mode not in ['k','replay']:
        stock()
    if mode not in ['k','replay']:
        env['BINDINGS'] = str(work/'pages.rs')
        run('rustc','--edition=2021','-O','oracle/bench.rs','-L',work,'-lstatic=pages','-o',work/'bench')
        rows = run(work/'bench').splitlines()
        stage['generated'] = int(rows[0].split()[1])
        assert stage['generated'] >= 1000000
        if mode == 'bench':
            print('fragment roots: Rust ns, K ns, checksum')
            print(*rows,sep='\n')
            return
    import fragments, observed
    if mode not in ['k','replay']:
        fragments.harvest(work,run,mode)
    tests = '\n'.join([cases(),fragments.vectors(literal),observed.vectors(literal),Path('oracle/private.lsrk').read_text()])
    stage['fragments']=len(Path('oracle/fragment.tsv').read_text().splitlines())
    stage['observed']=len(Path('oracle/observed.tsv').read_text().splitlines())
    replay = work/'replay.lsrk'
    replay.write_text(text+'\n'+tests)
    info = json.loads(run(laser,'test',replay,'--json'))
    assert info['ok'] and info['passed']==tests.count('pub fn test_')
    assert info['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=info['passed'],arms=info['arms'])
    if mode=='replay':
        return
    wasm = work/'replay.wasm'
    run(laser,'build',replay,'--release','--lean','--target=wasm32','-o',wasm)
    stage['wasm_passed'] = int(run('node','oracle/wasm.mjs',wasm))
    assert stage['wasm_passed'] == info['passed']
    stage['refused'] = []
    for before,after in [('if i==0: return false','if i==1: return false')]:
        assert before in text
        replay.write_text(text.replace(before,after,1)+'\n'+tests)
        bad = json.loads(run(laser,'test',replay,'--json',fail=True))
        assert bad['failed'] and not bad['ok']
        stage['refused'].append(before+' -> '+after)
    print(stage)
    if mode in ['harvest','check']:
        Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':
    main()
