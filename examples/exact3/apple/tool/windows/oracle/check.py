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
    if p.returncode:
        print(p.stdout[-3000:])
        raise RuntimeError(args)
    return p.stdout

def harvest():
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(env['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    path = tool/'src/build.rs'
    original = path.read_bytes()
    shutil.copyfile('oracle/harvest.rs',tool/'src/build/windows_reference.rs')
    path.write_bytes(original+b'\n#[cfg(test)] mod windows_reference;\n')
    try:
        cmd = ['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','windows_reference::windows_reference']
        result = run(cmd,tree,dict(env,WINDOWS_ROWS=str(work/'rows.json')))
        assert '1 passed' in result
    finally:
        path.write_bytes(original)
        (tool/'src/build/windows_reference.rs').unlink()
    data = (work/'rows.json').read_bytes()
    if 'record' in sys.argv:
        Path('oracle/vectors.json').write_bytes(data)
    assert data == Path('oracle/vectors.json').read_bytes()
    return json.loads(data)

def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s.encode())+'"'

def replay(rows):
    tests=[]
    for i,(kind,mask,expected) in enumerate(rows):
        args = ', '.join(f'{name}: {str(bool(mask & (1<<j))).lower()}' for j,name in enumerate(['scroll_edge','refresh','motion']))
        n=len(expected.encode())
        call=f'at_emit_effect_hooks({args}, edit dst: buf.as_mut_slice())'
        lines=[f'pub fn test_{kind}_{i}() -> bool:', '\tfacets no_gc, fuel',
               f'\tvar buf: FixedArray[u8, {max(1,n)}]=fixed_new()']
        if n:
            lines += [f'\tif {call[:-1]}.take_mut({n-1})) != -{n}: return false', '\tif buf[0]!=0: return false']
        lines += [f'\treturn {call}=={n} and buf.as_slice().eq_at(0, {literal(expected)})']
        tests.extend(lines)
    return '\n'.join(tests)+'\n'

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
    k='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    (work/'windows.lsrk').write_text(k)
    log=run([laser,'build','windows.lsrk','--release','--lean','--static-lib','libwindows.a','--emit-abi','abi'])
    print(log[-450:])
    match=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean|LEAN (\d+)/(\d+)',log)
    approved,total=[int(x) for x in match.groups() if x is not None]
    report['lean']=dict(approved=approved,residual=total-approved)
    if 'build' in sys.argv: return
    if 'bench' in sys.argv: return benchmark()
    rows=harvest() if 'replay' not in sys.argv else json.loads(Path('oracle/vectors.json').read_text())
    (work/'replay.lsrk').write_text(k+'\n'+replay(rows))
    data=json.loads(run([laser,'test','replay.lsrk','--json']))
    assert data['ok'] and data['passed']==len(rows) and [r['status'] for r in data['entries']]==['complete']
    report['replay']=dict(passed=data['passed'],arms=['optimized','sanitized','Pilot'])
    print(report['replay'])
    if 'replay' in sys.argv:
        report['mode']='committed vectors'
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
main()
