"""Rust is the offline oracle. No simctl operations or live devices."""
from pathlib import Path
import os, re, json, hashlib, subprocess
from replay import literal
from join import selected, tool
from integration import work, env, reference, tree
folder=Path('oracle/host')
tmp=work/'host-fixtures'
def source(name):
    base=[Path('vendor/base',n+'.lsrk').read_text() for n in ['fields','text','number']]
    if name=='edge':
        base+=[(folder/'vendor/base'/(n+'.lsrk')).read_text() for n in ['radix','pull','json']]
        base+=[selected(Path('../devices/values.lsrk').read_text(),'AtDevicesToken at_devices_parse at_devices_eq at_devices_member')]
    return re.sub('^from .*','','\n'.join(base+[(folder/(name+'.lsrk')).read_text()]),flags=re.M)
def driver(name):
    rust=(reference.parent/'tests/scroll_edge.rs').read_text()
    if name=='edge':
        # Only translate the three panicking setup assertions into comparable statuses.
        body=rust[rust.index('        let mut candidates:'):rust.index('        let (_, _, runtime_id, device_type)')]
        expr=rust[rust.index('    let broken_src ='):rust.index('    assert_ne!(\n        broken_src')]
        return ('fn choose(runtimes:&[serde_json::Value])->Option<(u32,bool,String,String)>{\n'+body+
                'candidates.into_iter().next()}\nfn broken(host_src:&str)->String{\n'+expr+'broken_src}\n'+(folder/'edge.rs').read_text())
    return (folder/(name+'.rs')).read_text()

def check(run,name,limit):
    temp=tmp/name
    temp.mkdir(exist_ok=True,parents=True)
    def execute(*args):
        return run(list(args),temp)
    laser=os.environ['LASER']
    k=source(name)
    (temp/'host.lsrk').write_text(k)
    log=execute(laser,'build','host.lsrk','--release','--lean','--static-lib','libhost.a','--emit-abi','abi')
    (temp/'compare.rs').write_text(driver(name))
    args=[]
    if name=='edge':
        for target in [Path(os.environ['CARGO_TARGET_DIR']),Path(env['CARGO_TARGET_DIR'])]:
            libraries=sorted((target/'debug').rglob('libserde_json-*.rlib'))
            if libraries: break
        dirs=sorted({p.parent for p in (target/'debug').rglob('*.rlib')})
        args=['--extern','serde_json='+str(libraries[-1])]+['-Ldependency='+str(d) for d in dirs]
        for path in ['apple/swift/App.swift','apple/scroll-edge/ScrollEdgeHost.swift']:
            (temp/Path(path).name).write_bytes((Path(os.environ['RUST_TREE'])/path).read_bytes())
    if args:
        (temp/'deps').write_text('\n'.join(args)+'\n')
        args=['@deps']
    execute('rustc','--edition=2021','-O','-Awarnings','compare.rs','-L','.','-l','static=host',*args,'-o','compare')
    stats=json.loads(execute('./compare',str(limit)))
    assert stats['generated']==limit
    tests=(folder/(name+'_tests.lsrk')).read_text()
    (temp/'test.lsrk').write_text(k+tests)
    result=json.loads(execute(laser,'test','test.lsrk','--json'))
    n=tests.count('pub fn test_')
    assert result['ok'] and result['passed']==n and result['arms']==['native-o3','native-asan-ubsan','pilot']
    execute(laser,'build','test.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','test.wasm')
    execute('node',str(tool/'oracle/wasm.js'),'test.wasm',str(n))
    match=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean|LEAN (\d+)/(\d+)',log)
    approved,total=[int(x) for x in match.groups() if x is not None]
    assert [entry['status'] for entry in result['entries']]==['complete']
    assert len(result['entries'][0]['tests'])==n and all(t['status']=='passed' for t in result['entries'][0]['tests'])
    return dict(lean=dict(approved=approved,residual=total-approved),**stats,arms=result['arms'],passed=n,wasm=n,sha256=hashlib.sha256((k+tests).encode()).hexdigest())

def products(build_tree):
    # The two original Rust targets have just produced these products.
    # Read the exact files they used, before the next adapter overwrites them.
    root=build_tree/'target/skelios'
    def product(label):
        directory,=root.glob('simulator-'+label+'-core-release')
        exe=Path(json.loads((directory/'product.json').read_text())['executable'])
        assert exe.is_file() and directory in exe.parents
        return directory,exe
    def symbols(binary,label):
        path=tmp/(label+'.nm')
        path.write_bytes(subprocess.check_output(['xcrun','nm',str(binary)],env=env))
        return path
    obj=[symbols(root/'compile-only'/('simulator-'+label+'-release')/'ExactHello.o',label)
         for label in ('hello-no-motion','motion-press-keyframes')]
    hello,motion=[product(label) for label in ('hello-p9-motion','motion-p9-linked')]
    args=obj+[symbols(exe,d.name) for d,exe in (hello,motion)]+[d/'link.map' for d,_ in (hello,motion)]
    assert all(p.stat().st_size for p in args)
    subprocess.run([tmp/'ios/compare','products',*args],check=True,env=env)
    paths=[]
    for label in ('hello','scroll-edge-p9-*'):
        matches=list(root.glob('simulator-'+label+'-core-release'))
        directory=max(matches,key=lambda d:(d/'product.json').stat().st_mtime_ns)
        exe=Path(json.loads((directory/'product.json').read_text())['executable'])
        assert exe.is_file() and directory in exe.parents
        paths.extend([directory/'symbols.txt',symbols(exe,directory.name)])
    assert all(p.stat().st_size for p in paths)
    subprocess.run([tmp/'edge/compare','products',*paths],check=True,env=env)
    return dict(motion=len(args),scroll=len(paths))
