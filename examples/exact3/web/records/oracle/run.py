import os, json, shutil, platform, subprocess, sys
from pathlib import Path

here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
commands = []

def run(args, cwd=here, capture=False, ok=True, **opts):
    print(*args, flush=True)
    commands.append(' '.join(map(str, args)).replace(str(work), '$TMPDIR').replace(laser,'$LASER'))
    result = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE if capture else None, **opts)
    if ok and result.returncode:
        print(result.stdout or '')
        result.check_returncode()
    return result

def harvest():
    tree = work/'reference'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    src = tree/'web/src'
    shutil.copy('oracle/harvest.rs', src/'web_records_harvest.rs')
    with (src/'provenance.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_harvest.rs"] mod web_records_harvest;\n')
    vec = work/'vectors.json'
    run(['cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_records_harvest'], tree,
        env=dict(os.environ, WEB_VECTORS=str(vec)))
    assert json.loads(vec.read_bytes()) == json.loads(Path('oracle/vectors.json').read_bytes())

def literal(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def tests(rows):
    lines = ['pub fn test_web_records_keys() -> bool:', '\tfacets no_gc, fuel',
             '\tvar buf: FixedArray[u8,128]=fixed_new()']
    for tag, raw, expected in rows:
        lines += [f'\tif web_records_key(path: {literal(raw)}, windows: false, edit dst: buf.as_mut_slice())!={len(expected.encode())}: return false',
                  f'\tif not buf.as_slice().eq_at(0,{literal(expected)}): return false']
    lines += ['\tif web_records_key(path: b"a", windows: false, edit dst: buf.as_mut_slice().take_mut(0))!=-1: return false',
              '\tif web_records_key(path: b"\\xff", windows: false, edit dst: buf.as_mut_slice().take_mut(2))!=-1: return false',
              '\tif web_records_key(path: b"\\xff", windows: false, edit dst: buf.as_mut_slice().take_mut(3))!=3: return false',
              '\tif web_records_key(path: b"a\\xff", windows: false, edit dst: buf.as_mut_slice().take_mut(3))!=-1: return false',
              '\treturn web_records_key(path: b"\\x5c", windows: true, edit dst: buf.as_mut_slice())==1 and buf[0]==47']
    return '@export_abi\n'+'\n'.join(lines)+'\n'

def join():
    from join import join as assemble
    return assemble(['paths.lsrk'])

def main():
    run(['python3','../../base/refresh.py','vendor/base'])
    if 'bench' in sys.argv:
        from bench import bench
        src = work/'records.lsrk'
        src.write_text(join())
        run([laser,'build',src,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'librecords.a'])
        bench(run,rust,work)
        return
    harvest()
    rows = json.loads(Path('oracle/vectors.json').read_text())
    src = work/'records.lsrk'
    src.write_text(join()+'\n'+tests(rows))
    arm = json.loads(run([laser,'test',src,'--json'],capture=True).stdout)
    print(arm)
    wasm = json.loads(run([laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'records.wasm','--json'],capture=True).stdout)
    wasm.pop('out')
    wasm['passed'] = int(run(['node','oracle/wasm.js',work/'records.wasm'],capture=True).stdout)
    assert wasm['passed'] == arm['passed']
    bad = work/'broken.lsrk'
    bad.write_text(src.read_text().replace('c=47','c=48'))
    reject = run([laser,'test',bad,'--json'],capture=True,ok=False)
    assert reject.returncode and json.loads(reject.stdout)['failed']>0
    src.write_text(join())
    native = json.loads(run([laser,'build',src,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'librecords.a','--json'], capture=True).stdout)
    native = {k:native[k] for k in ['ir_hash','verification_mode','lean_approved','lean_total','ok']}
    native['residual']=native['lean_total']-native['lean_approved']
    print(native)
    evidence = dict(compiler=os.environ["LASER_PIN"], exact3=os.environ["EXACT3_PIN"],
                    rustc=run(['rustc','--version'],capture=True).stdout.strip(),
                    host=platform.platform(), commands=commands, native=native, wasm=wasm, replay=arm, rejected=1, vectors=len(rows))
    Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')

if __name__ == '__main__':
    main()
