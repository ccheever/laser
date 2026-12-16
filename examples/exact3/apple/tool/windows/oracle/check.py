from pathlib import Path
import os, platform, json, shutil, subprocess, sys, re

env = os.environ
work = Path(env['WINDOWS_WORK']).resolve()
tree = work / 'exact3'
tool = tree / 'apple/tool'
root = Path.cwd()
laser = env['LASER']
native = env.copy()
for sdk in sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk')):
    native['SDKROOT'] = str(sdk)
report = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(),
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(), commands=[])

def run(args, cwd=work, settings=native):
    print(' '.join(args), flush=True)
    p = subprocess.run(args,cwd=cwd,env=settings,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    report['commands'].append(dict(cmd=' '.join(args),exit=p.returncode))
    if args[0]=='cargo': (work/'cargo.log').write_text(p.stdout)
    if 'test' in args and args[0]==laser: (work/'native.log').write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3000:])
        raise RuntimeError(args)
    return p.stdout

def harvest():
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(env['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    from fixtures import harness
    path=tool/'src/build/swift_hooks.rs'
    original=path.read_bytes()
    harness(tool,root)
    try:
        cmd = ['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','windows_reference::windows_reference']
        result = run(cmd,tree,dict(env,WINDOWS_ROWS=str(work/'rows.json')))
        assert '1 passed' in result
    finally:
        path.write_bytes(original)
        for name in ('windows_reference.rs','windows_columns.rs','windows_views.rs','windows_cases.in'): (tool/'src/build'/name).unlink()
    data = (work/'rows.json').read_bytes()
    if 'record' in sys.argv:
        Path('oracle/vectors.json').write_bytes(data)
    assert data == Path('oracle/vectors.json').read_bytes()
    return json.loads(data)

from replay import replay

def benchmark():
    src=Path(env["RUST_TREE"])/"apple/tool/src/build"
    def section(file,first,last):
        s=(src/file).read_text()
        lo=s.index(first)
        return s[lo:s.index(last,lo)+len(last)]
    # Reuse the original function and constants verbatim in a minimal optimized driver.
    pieces=["mod swift_hooks { pub struct SwiftHooks { pub scroll_edge:bool, pub refresh:bool, pub motion:bool } pub mod window_hooks {",
            section("window_hooks.rs","pub const SCROLL_EDGE_HOOKS", '";'), "}}",
            "mod swift_link {",section("swift_link.rs","pub(super) const REFRESH_HOOKS",'";'),"}",
            "mod motion {",section("motion.rs","pub(super) const MOTION_HOOKS","\n}"),"}",
            Path("oracle/bench.rs").read_text()]
    (work/"bench.rs").write_text("\n".join(pieces))
    run(["rustc","--edition=2021","-O","-Awarnings","bench.rs","-L",".","-l","static=windows","-o","bench"])
    result=run(["./bench"])
    print(result)
    lines=result.splitlines()
    Path("benchmark.json").write_text(json.dumps(dict(workload="32768 effect fragments, Rust then K columns",host=report["host"],compiler=env["K_PIN"],rustc=report["rustc"],capacity_bytes=lines[0].split()[1:],paired_ns=[list(map(int,line.split())) for line in lines[1:]]),indent=2)+"\n")

def main():
    from join import join
    k=join()
    (work/'windows.lsrk').write_text(k)
    log=run([laser,'build','windows.lsrk','--release','--lean','--static-lib','libwindows.a','--emit-abi','abi'])
    print(log[-450:])
    match=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean|LEAN (\d+)/(\d+)',log)
    approved,total=[int(x) for x in match.groups() if x is not None]
    report['lean']=dict(approved=approved,residual=total-approved)
    if 'build' in sys.argv: return
    if 'bench' in sys.argv: return benchmark()
    rows=harvest() if 'replay' not in sys.argv else json.loads(Path('oracle/vectors.json').read_text())
    if 'harvest' in sys.argv: return
    report['observations']=len(rows)
    rows=[json.loads(r) for r in dict.fromkeys(json.dumps(r) for r in rows)]
    tests=replay(k,rows)
    total=tests.count('pub fn test_')
    (work/'replay.lsrk').write_text(k+'\n'+tests)
    data=json.loads(run([laser,'test','replay.lsrk','--json']))
    assert data['ok'] and data['passed']==total and [r['status'] for r in data['entries']]==['complete']
    report['replay']=dict(passed=data['passed'],arms=['optimized','sanitized','Pilot'])
    print(report['replay'])
    run([laser,'build','replay.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o','windows.wasm'])
    print(run(['node',str(root/'../oracle/wasm.js'),'windows.wasm',str(total)]))
    report['wasm']=total
    if 'replay' in sys.argv:
        report['mode']='committed vectors'
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
main()
