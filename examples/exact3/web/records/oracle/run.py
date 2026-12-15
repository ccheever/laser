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
    result = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE if capture else opts.pop('stdout_file',None), **opts)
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
    shutil.copy("oracle/fields.rs", src/"web_records_fields.rs")
    with (src/'provenance.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_harvest.rs"] mod web_records_harvest;\n')
    shutil.copy('oracle/receipt.rs', src/'web_records_receipt.rs')
    with (src/'build_record.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_receipt.rs"] pub(crate) mod web_records_receipt;\n')
    vec = work/'vectors.json'
    run(['cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_records_harvest'], tree,
        env=dict(os.environ, WEB_VECTORS=str(vec)))
    assert json.loads(vec.read_bytes()) == json.loads(Path('oracle/vectors.json').read_bytes())

from replay import tests

def join():
    from join import join as assemble
    return assemble(sorted(here.glob('*.lsrk')))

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
    from faults import faults
    broken=src.read_text()
    for before,after,_ in faults:
        assert before in broken,before
        broken=broken.replace(before,after,1)
    bad.write_text(broken)
    reject = run([laser,'test',bad,'--json'],capture=True,ok=False)
    assert reject.returncode and json.loads(reject.stdout)['failed']>0
    failures=json.loads(reject.stdout)['failures']
    print(str(failures)[:350])
    for _,_,tag in faults: assert 'test_web_records_'+tag in str(failures),tag
    src.write_text(join())
    native = json.loads(run([laser,'build',src,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'librecords.a','--json'], capture=True).stdout)
    native = {k:native[k] for k in ['ir_hash','verification_mode','lean_approved','lean_total','ok']}
    native['residual']=native['lean_total']-native['lean_approved']
    print(native)
    evidence = dict(compiler=os.environ["LASER_PIN"], exact3=os.environ["EXACT3_PIN"],
                    rustc=run(['rustc','--version'],capture=True).stdout.strip(),
                    host=platform.platform(), commands=commands, native=native, wasm=wasm, replay=arm, faults=[x[0] for x in faults], rejected_tests=len(failures), vectors=len(rows))
    Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')

if __name__ == '__main__':
    main()
