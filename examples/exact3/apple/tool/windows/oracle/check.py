from pathlib import Path
import os, platform, json, shutil, subprocess, sys, re, hashlib, collections

env = os.environ
work = Path(env['WINDOWS_WORK']).resolve()
tree = work / 'integration'
tool = tree / 'apple/tool'
root = Path.cwd()
laser = env['LASER']
native = env.copy()
for sdk in sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk')):
    native['SDKROOT'] = str(sdk)
version=subprocess.check_output([laser,'--version'],text=True).strip()
pin=re.search(r'git=([0-9a-f]+)',version)[1]
assert pin==env['K_PIN']
report = dict(compiler_pin=pin, compiler=version, rust_pin=env['EXACT3_PIN'], host=platform.platform(),
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(), commands=[])

def run(args, cwd=work, settings=native):
    print(' '.join(args), flush=True)
    p = subprocess.run(args,cwd=cwd,env=settings,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    command=' '.join(args).replace(laser,'laser').replace(str(root)+'/','')
    report['commands'].append(dict(cmd=command.replace(str(root.parent)+'/','../'),exit=p.returncode))
    if args[0]=='cargo': (work/'cargo.log').write_text(p.stdout)
    if 'test' in args and args[0]==laser: (work/'native.log').write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3000:])
        raise RuntimeError(args)
    return p.stdout

def harvest():
    import integration as i
    i.prepare()
    from fixtures import harness
    path=tool/'src/build/swift_hooks.rs'
    original=path.read_bytes()
    harness(tool,root)
    try:
        cmd = ['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','windows_reference::windows_reference']
        result = run(cmd,tree,dict(i.env,WINDOWS_ROWS=str(work/'rows.json')))
        assert '1 passed' in result
    finally:
        path.write_bytes(original)
        for name in ('windows_reference.rs','windows_columns.rs','windows_views.rs','windows_cases.in'): (tool/'src/build'/name).unlink()
    data = (work/'rows.json').read_bytes()
    if 'record' in sys.argv:
        Path('oracle/vectors.json').write_bytes(data)
        shutil.copyfile(work/'rows.providers.json','oracle/providers.json')
    assert (work/'rows.providers.json').read_bytes()==Path('oracle/providers.json').read_bytes()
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
    Path("benchmark.json").write_text(json.dumps(dict(workload="32768 effect fragments, Rust then K columns",host=report["host"],compiler=env["K_PIN"],rustc=report["rustc"],capacity_bytes=list(map(int,lines[0].split()[1:])),
        paired_ns=[list(map(int,line.split()[:2])) for line in lines[1:]],
        rust_repeat_ns=[int(line.split()[2]) for line in lines[1:]]),indent=2)+"\n")

def grammar(k):
    source=(Path(env['RUST_TREE'])/'apple/tool/src/build/window_hooks.rs').read_text()
    rust=source[source.index('fn swift_detent_expr'):source.index('#[cfg(test)]')]
    (work/'grammar.rs').write_text(rust+Path('oracle/generate.rs').read_text())
    (work/'grammar.lsrk').write_text(k+'\n'+Path('oracle/grammar.lsrk').read_text())
    run([laser,'build','grammar.lsrk','--release','--lean','--static-lib','libgrammar.a','--emit-abi','abi'])
    run(['rustc','--edition=2021','-Awarnings','-O','grammar.rs','-L','.','-l','static=grammar','-o','grammar'])
    trials,invalid,expressions=map(int,run(['./grammar']).split())
    assert trials>=1000000 and invalid and expressions
    report['generated']=dict(per_entry=trials,invalid_utf8=invalid,accepted_expressions=expressions)
    print(report['generated'],flush=True)

def combined():
    sys.path.insert(0,str(root.parent/'oracle'))
    env['AT_WORK']=str(work)
    import combined as lead
    previous=Path.cwd()
    try:
        os.chdir(root.parent)
        lead.ROOT=root.parent
        code,paths=lead.graph(['controls','selection','windows'])
    finally:
        os.chdir(previous)
    (work/'joined.lsrk').write_text(code)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    result=run([laser,'build','joined.lsrk','--release','--lean','--static-lib','libjoined.a','--emit-abi','joined-abi'])
    a,total=lead.approvals(result)
    report['joined']=dict(files=len(paths),approved=a,residual=total-a)
    print(report['joined'])

def main():
    from join import join
    latest=max((d for d in Path('../../../base/snapshot').iterdir() if d.name.isdigit()),key=lambda d:int(d.name))
    report['base']={}
    for dep in sorted(Path('.').glob('**/vendor/base/*.lsrk')):
        assert dep.read_bytes()==(latest/dep.name).read_bytes(),dep
        print(dep,'equals base snapshot',latest.name,flush=True)
        report['base'][str(dep)]=latest.name
    assert report['base']
    for dep in Path('oracle/probes/vendor/scene').glob('*.lsrk'):
        assert dep.read_bytes()==(Path('../../../scene')/dep.name).read_bytes(),dep
    k=join()
    report['k_sha256']=hashlib.sha256(k.encode()).hexdigest()
    (work/'windows.lsrk').write_text(k)
    log=run([laser,'build','windows.lsrk','--release','--lean','--static-lib','libwindows.a','--emit-abi','abi'])
    print(log[-450:])
    match=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean|LEAN (\d+)/(\d+)',log)
    approved,total=[int(x) for x in match.groups() if x is not None]
    report['lean']=dict(approved=approved,residual=total-approved)
    if 'build' in sys.argv: return
    if 'grammar' in sys.argv: return grammar(k)
    if 'join' in sys.argv: return combined()
    if 'bench' in sys.argv: return benchmark()
    if 'mutate' in sys.argv:
        from mutation_check import counts
        print(counts(k,force=True))
        return
    rows=harvest() if 'replay' not in sys.argv else json.loads(Path('oracle/vectors.json').read_text())
    if 'harvest' in sys.argv: return
    report['observations']=len(rows)
    rows=[json.loads(r) for r in dict.fromkeys(json.dumps(r) for r in rows)]
    report['distinct']=dict(collections.Counter(row[0] for row in rows))
    report['vectors_sha256']=hashlib.sha256(Path('oracle/vectors.json').read_bytes()).hexdigest()
    tests=replay(k,rows)
    total=tests.count('pub fn test_')
    (work/'replay.lsrk').write_text(k+'\n'+tests)
    data=json.loads(run([laser,'test','replay.lsrk','--json']))
    assert data['ok'] and data['passed']==total and [r['status'] for r in data['entries']]==['complete']
    assert len(data['entries'][0]['tests'])==total and all(t['status']=='passed' for t in data['entries'][0]['tests'])
    assert data['arms']==['native-o3','native-asan-ubsan','pilot']
    report['replay']=dict(passed=data['passed'],arms=data['arms'],private=total-len(rows))
    print(report['replay'])
    run([laser,'build','replay.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o','windows.wasm'])
    print(run(['node',str(root/'../oracle/wasm.js'),'windows.wasm',str(total)]))
    report['wasm']=total
    if 'replay' in sys.argv:
        (work/'replay.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    grammar(k)
    from overflow import check as overflow_check
    report['route_overflow']=overflow_check(run)
    combined()
    from mutation_check import counts
    report['mutations']=counts(k)
    from probecheck import check as motion_fixtures
    from hostcheck import check as host_fixtures
    from probe_sweep import verify as fixture_mutations
    report['motion_fixtures']=motion_fixtures(run,1000000)
    report['host_fixtures']={name:host_fixtures(run,name,1000000) for name in ('edge','ios')}
    report['fixture_mutations']={name:fixture_mutations(name) for name in ('motion','round3','edge','ios')}
    report['rung2']=True
    if 'verify' in sys.argv:
        (work/'verified.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    from results import integration
    report['rung3']=integration(report,k)
    if not report['integration']['parity']:
        raise SystemExit('Integration failures recorded in evidence.json')

if __name__=='__main__':
    try:
        main()
    finally:
        if len(sys.argv)==1:
            Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
