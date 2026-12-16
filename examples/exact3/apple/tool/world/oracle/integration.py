import os, shutil, subprocess, re, json, hashlib
from pathlib import Path

root=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['TMPDIR']).resolve()
tree=work/'tree'
def signature():
    h=hashlib.sha256()
    for p in [work/'world.lsrk', *sorted(Path('oracle/adapter').glob('*.rs'))]:
        h.update(p.read_bytes())
    h.update(os.environ['K_PIN'].encode())
    h.update(os.environ['EXACT3_PIN'].encode())
    return h.hexdigest()

def prepare():
    if tree==root or root in tree.parents: raise ValueError('scratch tree required')
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
    tool=tree/'apple/tool'
    src=tool/'src/build'
    original=root/'apple/tool/src/build'
    for file in ('world.rs','world_target.rs','world_audit.rs'):
        adapter=Path('oracle/adapter')/file
        shutil.copyfile(adapter if adapter.exists() else original/file,src/file)
    with (src/'world.rs').open('a') as f: f.write(Path('oracle/adapter/archive.rs').read_text())
    shutil.copyfile('oracle/adapter/bridge.rs',src/'bridge.rs')
    shutil.copyfile(work/'abi/world.rs',src/'bindings.rs')
    (tool/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("WORLD_LIB"));
    println!("cargo:rustc-link-lib=static=world");
    println!("cargo:rerun-if-changed={}/libworld.a", env!("WORLD_LIB"));
}''')
    for file in ['world_tests.rs','world_audit_tests.rs','../../tests/plant_life_world.rs']:
        assert (original/file).read_bytes()==(src/file).read_bytes()

def run(name, args, options=()):
    cmd=['cargo','test','--offline','--locked',*args,'--','--test-threads=1',*options]
    env=dict(os.environ, WORLD_LIB=str(work),CARGO_PROFILE_DEV_DEBUG='0',CARGO_NET_OFFLINE='true')
    # tempfile appends a directory and socket name. The linked Cargo path
    # can leave too few bytes for Darwin's sockaddr_un.sun_path.
    if 'LANE_ROOT' in env:
        env['TMPDIR']=str(Path(env['LANE_ROOT'])/'scratch')
    for key in ('CARGO_MANIFEST_DIR','CARGO_PROFILE_RELEASE_PANIC','CARGO_PROFILE_RELEASE_LTO'):
        env.pop(key,None)
    log=work/(name+'.log')
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    data=log.read_text(errors='replace')
    # Nested fixture Cargo commands and isolated test subprocesses emit
    # their own reports. Only the last summary of each outer binary counts.
    pattern=r'^     Running (?:unittests |tests/)[^\n]*?\('+re.escape(str(work.parent))+r'/debug/|^   Doc-tests '
    chunks=re.split(pattern,data,flags=re.M)[1:]
    summaries=[re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',chunk,re.M) for chunk in chunks]
    counts=[x[-1] for x in summaries if x]
    result=dict(command=' '.join(cmd),status=p.returncode,suites=len(counts),passed=sum(int(x[0]) for x in counts),failed=sum(int(x[1]) for x in counts),ignored=sum(int(x[2]) for x in counts),nested_reports=sum(len(x)-1 for x in summaries if x))
    result['incomplete']=len(chunks)-len(counts)
    result['infrastructure_errors']=[line for line in data.splitlines()
        if line.startswith("error: ") and not re.match(r"error: (test failed, to rerun pass |\d+ targets? failed:)",line)]
    if p.returncode:
        excerpts=re.findall(r'^---- [^\n]* stdout ----.*?(?=\n---- |\nfailures:|\Z)',data,re.M|re.S)
        details=[line for line in data.splitlines() if line.startswith('error: Bun ')]
        result['refusal']='\n'.join(details+[x[:2000] for x in excerpts]+[data[-900:]]).replace(str(tree),'$TREE').replace(str(work),'$WORK').replace(str(work.parent),'$TARGET')
        result['failures']=sorted(set(re.findall(r'^---- (\S+) stdout ----',data,re.M)))
    if not counts and not p.returncode: raise ValueError('No top-level suites in '+str(log))
    (work/(name+'.json')).write_text(json.dumps(result,indent=2)+'\n')
    print(result,flush=True)
    return result
def check(full):
    prepare()
    results={}
    results['world']=run('world-tests',['-p','exact-apple-tool','--lib','build::world::'])
    if os.uname().sysname=='Darwin':
        results['plant']=run('plant',['-p','exact-apple-tool','--test','plant_life_world'],['--ignored'])
        results['macos']=run('macos',['-p','exact-macos','--no-fail-fast'])
        if full: results['apple']=run('apple',['-p','exact-apple-tool','--no-fail-fast'])
    else:
        results['plant']=dict(skipped='Requires Xcode and iOS Simulator SDK')
        results['macos']=dict(skipped='Requires AppKit')
        if full: results['apple']=dict(skipped='Full suite requires Swift and Apple SDKs')
    for name, result in results.items(): result['name']=name
    report=dict(signature=signature(),tests=list(results.values()),claimed=False)
    (work/'integration.json').write_text(json.dumps(report,indent=2)+'\n')
    return results
if __name__=='__main__':
    import sys
    result=check('full' in sys.argv)
    if 'full' in sys.argv:
        from controls import gate
        print(gate.verify(list(result.values())))
    elif any(x.get('status',0) for x in result.values()): sys.exit(1)
