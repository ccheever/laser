from pathlib import Path
import ast, hashlib, json, lzma, os, platform, re, shutil, subprocess, sys
from bootstrap import prepare, tree, w, workspace_env
from bench import benchmark, prepare_benchmark
from join import join
from mutant import program
from bypass import bypass
from mutations import mutations
import integration, results, faults, wave_vectors

root=Path.cwd()
env=os.environ
laser=env['LASER']
w.mkdir(exist_ok=True,parents=True)
rust=Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
kenv=env.copy()
if env.get('AT_SDKROOT'):
    kenv['SDKROOT']=env['AT_SDKROOT']
elif platform.system()=='Darwin' and shutil.which('pkgutil'):
    # Prefer the previous SDK's linker stubs when the system SDK is too new.
    package='com.apple.pkg.CLTools_SDK_macOS_LMOS'
    info=subprocess.run(['pkgutil','--pkg-info',package],capture_output=True,text=True)
    if info.returncode==0:
        volume=Path(re.search('^volume: (.*)$',info.stdout,re.M)[1])
        files=subprocess.check_output(['pkgutil','--files',package],text=True)
        for item in files.splitlines():
            if re.search(r'MacOSX26[.0-9]*\.sdk$',item) and (volume/item).is_dir():
                kenv['SDKROOT']=str(volume/item)
                break

def execute(*args):
    print(*args,flush=True)
    return subprocess.check_output(args,cwd=w,env=kenv if args[0]==laser else env,text=True)

def save(path,data):
    path.write_text(json.dumps(data,indent=2)+'\n')

def build():
    latest=max(p for p in Path('../../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    for copy in Path('vendor/base').rglob('*'):
        if copy.is_file():
            assert copy.read_bytes()==(latest/copy.relative_to('vendor/base')).read_bytes(),copy
            print(copy,'snapshot',latest.name)
    join(w)
    args=['build','seeds.lsrk','--release','--lean','--static-lib','libseeds.a','--emit-abi','abi']
    log=execute(laser,*args)
    print(log)
    approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    assert env['K_PIN'][:12] in (w/'abi/seeds.rs').read_text().splitlines()[0]
    return dict(command='laser '+' '.join(args),snapshot=latest.name,approved=approved,residual=total-approved,
                sha256=hashlib.sha256((w/'seeds.lsrk').read_bytes()).hexdigest())

def reference():
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # The source archive has no .git. The prebuilt stamp test enumerates
    # cached and untracked inputs with git ls-files in the workspace.
    if not (tree/'.git').exists():
        subprocess.run(['git','init','--quiet'],cwd=tree,check=True)
    tool=tree/'apple/tool'
    assert not (rust/'apple/tool/build.rs').exists()
    for p in ['build.rs','src/build/wire.rs','src/build/names.rs','src/build/wide.rs']:
        (tool/p).unlink(missing_ok=True)
    shutil.copyfile(rust/'apple/tool/src/build/seed_patches.rs',tool/'src/build/seed_patches.rs')
    prepare()
    args=['cargo','run','--locked','--offline','-p','exact-apple-tool','--example','harvest']
    with (w/'vectors.jsonl').open('w') as f:
        subprocess.run(args,cwd=tree,env=workspace_env(),stdout=f,check=True)
    return verify_inputs()

def verify_inputs():
    raw=(w/'vectors.jsonl').read_bytes()
    assert raw==lzma.decompress(Path('oracle/vectors.jsonl.xz').read_bytes())
    rom,escapes=[ast.literal_eval(line.split('=',1)[1]) for line in Path('table.lsrk').read_text().splitlines() if line.startswith('const ')]
    assert rom==(tree/'registry.bin').read_bytes()
    execute('rustc','--edition=2021',root/'oracle/debug.rs','-o','debug')
    assert escapes==ast.literal_eval('b"'+execute('./debug')+'"')
    code=(rust/'apple/tool/src/build/seed_patches.rs').read_text()
    (w/'original.rs').write_text(code[code.index('pub(super) fn emit_release'):code.index('#[cfg(test)]')])
    shutil.copy('oracle/hooks.rs',w)
    execute('rustc','--edition=2021','hooks.rs','-o','hooks')
    assert execute('./hooks')==Path('oracle/hooks.txt').read_text()
    return dict(command='cargo run --locked --offline -p exact-apple-tool --example harvest',
                vectors=len(raw.splitlines())-1,registry_bytes=len(rom),escape_boundaries=len(escapes)//4,
                inputs_sha256=hashlib.sha256(raw).hexdigest())

def differential():
    source=program(w,False)
    count=source.count('\npub fn test_')
    (w/'all.lsrk').write_text(source)
    tests=json.loads(execute(laser,'test','all.lsrk','--pilot-fuel','200000000','--json'))
    assert tests['ok'] and tests['passed']==count and len(tests['arms'])==3 and not tests['fuel_exhausted'],tests
    tests['command']='laser test all.lsrk --pilot-fuel 200000000 --json'
    save(w/'tested.json',tests)
    (w/'portable.lsrk').write_text(source.replace('\npub fn test_','\n@export_abi\npub fn test_'))
    args=['build','portable.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','seeds.wasm']
    print(execute(laser,*args))
    ran=int(execute('node',root/'oracle/wasm.js','seeds.wasm',str(count)))
    assert ran==count
    tests['wasm']=dict(command='laser '+' '.join(args)+' && node oracle/wasm.js seeds.wasm '+str(count),passed=ran)
    save(w/'tested.json',tests)
    return tests

def extended():
    names=bypass()
    save(w/'bypass.json',names)
    # Compile the checked-in original module on the same optimized path as the benchmark.
    benchmark_project=prepare_benchmark(rust)
    shutil.copyfile('oracle/generated.rs',benchmark_project/'src/generated.rs')
    shutil.copyfile('oracle/fuzz.rs',benchmark_project/'src/main.rs')
    shutil.copyfile('oracle/adapter/wire.rs',benchmark_project/'src/wire.rs')
    args=['cargo','rustc','--locked','--offline','--release','--manifest-path','bench/Cargo.toml',
          '--bin','exact-apple-tool','--','-L',f'native={w}','-l','static=seeds']
    subprocess.run(args,cwd=w,env=dict(env,SEEDS_WORK=str(w),CARGO_TARGET_DIR=str(w/'quick')),check=True)
    simple,mixed=execute('quick/release/exact-apple-tool').splitlines()
    cases,errors=map(int,simple.split())
    generated=json.loads(mixed)
    assert cases==generated['cases']==generated['paged_apply']==generated['phase_zero_paths_per_entry']==1_000_000
    assert all(generated['opens']) and all(generated['patch_counts'])
    result=dict(command='cargo rustc --locked --offline --release (oracle/fuzz.rs)',cases=cases,refusals=errors,mixed=generated)
    save(w/'generated.json',result)
    return result

def mutation_results():
    original=env.get("SDKROOT")
    try:
        env.update(kenv)
        return mutations()
    finally:
        if original is None: env.pop("SDKROOT",None)
        else: env["SDKROOT"]=original

def main():
    proof=build()
    if sys.argv[1:]==['build']: return
    if sys.argv[1:]==['large']:
        import large
        save(Path('large.json'),large.compare(rust,proof))
        return
    if sys.argv[1:]==['bench']:
        save(Path('bench.json'),benchmark(rust))
        return
    if sys.argv[1:] not in ([],['replay']): raise SystemExit('usage: ./check.sh [build|bench|large|replay]')
    inputs=reference()
    differential()
    wave_vectors.check_waves(kenv)
    faults.check(kenv)
    extended()
    import local
    local.run()
    mutation_results()
    data=results.replay(proof,inputs)
    if sys.argv[1:]==['replay']: return
    save(w/'rust-ratchet.json',integration.reference_ratchet())
    integration.overlay()
    binaries=integration.binaries()
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as pool:
        waves=pool.submit(integration.wave_runs,binaries)
        save(w/'libraries.json',integration.libraries())
        save(w/'waves.json',waves.result())
    results.record(data)

if __name__=='__main__': main()
