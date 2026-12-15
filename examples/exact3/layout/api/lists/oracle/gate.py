import os, sys, json, shutil, platform, hashlib, subprocess, lzma, struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.append(str(ROOT.parent/'oracle'))
import workspace as ws
import run as core
os.chdir(ROOT)
core.SOURCES=[ROOT.parent/p for p in core.SOURCES]
OUT=ws.OUT=core.OUT=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'layout-lists'
OUT.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(OUT)
RUST=ws.RUST
LASER=core.LASER

def harvest():
    work=ws.mirror('observed')
    src=work/'layout/api/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod list_wire;\n')
    path=src/'list_wire.rs'
    shutil.copyfile('oracle/wire.rs',path)
    with path.open('a') as f:
        f.write("""
pub fn observe_item(v:PlacedChild) {
    observe(vec![v.offset.x.raw() as u32 as u64,v.offset.y.raw() as u32 as u64,v.fragment.0 as u64]);
}
pub fn observe(a: Vec<u64>) {
    use std::{io::Write,fs::OpenOptions};
    let Some(path)=std::env::var_os("LIST_TRACE") else {return};
    let line=format!("{}\\n",a.iter().map(u64::to_string).collect::<Vec<_>>().join(" "));
    OpenOptions::new().append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
}
""")
    path=src/'space.rs'
    path.write_text(ws.method(path.read_text(),'normalize_for',
        'crate::list_wire::observe(crate::list_wire::encode(self,deps,hints));'))
    path=src/'child_list.rs'
    code=path.read_text().replace('items.into_iter().peekable()', 'items.into_iter().inspect(|v|crate::list_wire::observe_item(*v)).peekable()')
    code=ws.method(code,'push_inner','crate::list_wire::observe_item(child);')
    code=ws.method(code,'replace','crate::list_wire::observe_item(item);')
    path.write_text(code)
    log=OUT/'trace' 
    log.write_text('')
    result=ws.suite(work,'exact-layout','--','--include-ignored',env={'LIST_TRACE':str(log)})
    observed=log.read_text().splitlines()
    lines=[x for x in observed if len(x.split())==44]
    placed=[x for x in observed if len(x.split())==3]
    assert placed and lines and len(placed)+len(lines)==len(observed)
    (OUT/'placed').write_text('\n'.join(sorted(set(placed)))+'\n')
    result.update(child_calls=len(placed),child_values=len(set(placed)))
    (OUT/'inputs').write_text('\n'.join(sorted(set(lines)))+'\n')
    result.update(calls=len(lines),unique=len(set(lines)))
    return result

if __name__=='__main__' and sys.argv[1:]==['harvest']:
    print(harvest())
    sys.exit()

def command(*args,cwd=OUT,**kw):
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True,**kw)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def join():
    return core.join()+'\n'+'\n'.join(Path(f).read_text() for f in Path('SOURCES').read_text().split())+'\n'

def generate():
    flags=core.rust()
    command('rustc',*flags,ROOT/'oracle/make.rs','-o',OUT/'make',cwd=RUST)
    command(OUT/'make')
    data=(OUT/'cases').read_bytes()
    assert data and len(data)%648==0
    return data

def tests(data):
    s=Path('oracle/replay.lsrk').read_text()
    trace=(OUT/'intern').read_bytes()
    lit=''.join(rf'\x{x:02x}' for x in trace)
    s+=f'\npub fn test_la_lists_intern() -> u32:\n\tfacets fuel\n\treturn la_lists_interner_cases(b"{lit}")\n'
    s+=Path('oracle/lane_test.lsrk').read_text()
    lane=(OUT/'lanes').read_bytes()
    lit=''.join(rf'\x{x:02x}' for x in lane)
    s+=f'\npub fn test_la_lists_lane_items() -> u32:\n\tfacets fuel\n\treturn la_lists_lane_trace(b"{lit}")\n'
    hashes=(OUT/'hashes').read_bytes()
    data=b''.join(a+b for a,b in zip([data[i:i+648] for i in range(0,len(data),648)], [hashes[i:i+8] for i in range(0,len(hashes),8)],strict=True))
    for i in range(0,len(data),656*64):
        block=data[i:i+656*64]
        lit=''.join(f'\\x{x:02x}' for x in block)
        s+=f'\npub fn test_la_lists_spaces_{i}() -> bool:\n\tfacets fuel\n\treturn la_lists_cases(data: b"{lit}", count: {len(block)//656})\n'
    from traces import child_tests
    s+=Path('oracle/child_test.lsrk').read_text()+'\n'+child_tests(OUT)[0]
    return s

def main():
    e=dict(exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',compiler=Path(os.environ.get('KPORT','../oracle'),'compiler-pin').read_text().strip(),host=platform.platform())
    src=join()+Path('oracle/probe.lsrk').read_text()+Path('oracle/lane_abi.lsrk').read_text()+Path('oracle/child_abi.lsrk').read_text()
    path=OUT/'lists.lsrk'
    path.write_text(src)
    if sys.argv[1:]==['source']: return
    e['rung1']={'commands':['laser verify lists.lsrk --target={native64,wasm32} --lean --json','laser build lists.lsrk --release --lean --target=native64 --emit-abi . --static-lib liblists.a','laser build lists.lsrk --release --lean --target=wasm32 -o lists.wasm']}
    for target in ['native64','wasm32']:
        e['rung1'][target]=core.verify(path,target)
        args=['--emit-abi',OUT,'--static-lib',OUT/'liblists.a'] if target=='native64' else ['-o',OUT/'lists.wasm']
        core.build(path,target,args)
    if sys.argv[1:]==['build']: return
    if sys.argv[1:]==['adapter']:
        from adapter.integrate import adapt
        return adapt(ws,command)
    if sys.argv[1:]==['bench']:
        from bench import bench
        return bench(command,core,OUT,RUST)
    trace=harvest() if 'quick' not in sys.argv else {}
    data=generate()
    replay=OUT/'replay.lsrk'
    replay.write_text(src+tests(data))
    result=json.loads(command(LASER,'test',replay,'--json'))
    print(result)
    assert result['ok'] and result['passed'] and not result['failed']
    e['rung2']=dict(commands=['cargo build --offline --locked --release -p exact-layout','rustc oracle/make.rs --extern exact_layout=<rlib> -o make','./make','laser test replay.lsrk --json'],harvest=trace,vectors=len(data)//648,sha256=hashlib.sha256(data).hexdigest(),tests=result)
    if 'quick' not in sys.argv:
        import mutate
        e['rung2']['wasm']=int(command('node',ROOT/'oracle/check.mjs'))
        e['rung2']['commands']+=['node oracle/check.mjs','laser test changed.lsrk --json per seeded mutation']
        e['rung2']['rejected']=mutate.reject(LASER,OUT,replay.read_text())
        assert data==lzma.decompress(Path('oracle/vectors.xz').read_bytes())
        from adapter.integrate import adapt
        e['rung2']['traces']={}
        for name,width in [('hashes',8),('intern',20),('lanes',44)]:
            raw=(OUT/name).read_bytes()
            assert raw==Path('oracle',name+'.bin').read_bytes()
            e['rung2']['traces'][name]=len(raw)//width
        e['rung3']={'suites':adapt(ws,command),'scope':'space.rs, lanes.rs','binding':'rustc --edition=2024 --crate-type=rlib --crate-name=lists_k -Copt-level=3 lists.rs -Lnative=. -lstatic=lists'}
        e['passed']=True
        Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')

if __name__=='__main__': main()
