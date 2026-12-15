"""Discover actual host capabilities before selecting the pinned test cases."""
import csv,json,os,re,shutil
from pathlib import Path

def bun(run,work,tree):
    pin=json.loads((tree/'package.json').read_text())['packageManager'].split('@')[1]
    def version(text):
        return tuple(map(int,text.split('.')))
    assert re.fullmatch(r'\d+\.\d+\.\d+',pin)
    candidates=[os.environ.get('BUN'),shutil.which('bun')]
    if 'HOME' in os.environ:
        # The reference's game/web/bun-pin.mjs documents this install location.
        candidates.append(Path.home()/('.bun-'+pin)/'bin/bun')
    for candidate in filter(None,candidates):
        exe=shutil.which(str(candidate))
        if not exe: continue
        found=run(exe,'--version').strip()
        if version(found)<version(pin): continue
        folder=work/'bin'
        folder.mkdir(exist_ok=True)
        (folder/'bun').symlink_to(Path(exe).resolve())
        os.environ['PATH']=str(folder)+os.pathsep+os.environ['PATH']
        return found
    return None

def registration(run,game,log,work):
    # Run the same JS assertions under Node. Cargo supplies the manifest
    # fields normally loaded by Bun.TOML. Never claim the Bun test ran.
    package='exact-game-tiles'
    meta=json.loads(run('cargo','metadata','--offline','--locked','--no-deps','--format-version=1',cwd=game))
    crate,=[p for p in meta['packages'] if p['name']==package]
    paths=[dict(name=t['name'],path=t['src_path']) for t in crate['targets'] if 'test' in t['kind']]
    assert paths and any(t['name']=='suite' for t in paths)
    manifest=dict(package=dict(name=package),test=paths)
    check=(game/'render-core/tests/suite/registered.mjs').read_text()
    assert check.count('Bun.TOML.parse(')==1
    script=check[check.index('import assert '):].replace("Bun.TOML.parse(readFileSync('Cargo.toml', 'utf8'))",json.dumps(manifest))
    program=work/'registration.mjs'
    program.write_text(script)
    binary,=re.findall(r'Running tests/suite\.rs \((.*)\)',log)
    run('node',program,Path(game,binary).resolve(),cwd=game/'tiles')

def capabilities(run,game,tree,work):
    path=game/'2d/tests/g2_host.rs'
    assert not path.exists()
    path.write_text('''
#[test]
fn probe() {
    use exact_gpu_device::Capabilities;
    use exact_gpu_wgpu::WgpuDevice;
    match pollster::block_on(WgpuDevice::new(Capabilities::default())) {
        Ok(_)=>println!("G2_DEVICE_READY"),
        Err(e) if e.starts_with("no adapter;")=>println!("G2_DEVICE_ABSENT {e}"),
        Err(e)=>panic!("device setup failed: {e}"),
    }
}
''')
    try:
        output=run('cargo','test','--offline','--locked','-p','exact-game-2d','--test','g2_host','--','--nocapture',cwd=game)
    finally:
        path.unlink()
    available='G2_DEVICE_READY' in output
    assert available != ('G2_DEVICE_ABSENT' in output)
    runtime=bun(run,work,tree)
    skipped=[]
    optional=[]
    if not available:
        with Path(__file__).with_name('device.tsv').open() as f:
            for package,file,name,kind in csv.reader(f,delimiter='\t'):
                assert kind in ('required','optional')
                (skipped if kind=='required' else optional).append([package,file,name])
    if not runtime:
        skipped.append(['tiles','tests/suite.rs','every_test_file_is_registered'])
    for row in skipped:print('NOT RUN',*row,flush=True)
    for row in optional:print('GPU PORTION NOT RUN',*row,flush=True)
    return dict(device=available,bun=runtime,skipped=skipped,optional_gpu=optional)

def arguments(host):
    return [a for _,_,name in host['skipped'] for a in ('--skip',name)]
