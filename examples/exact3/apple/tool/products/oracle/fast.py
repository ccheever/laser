"""Use the original replay digest for retained results and --fast for new ones."""
from pathlib import Path
import json, os, sys, hashlib, shutil, tempfile, subprocess
import check, sweep as legacy, projection

def inputs(name):
    if name=='manifest.lsrk':
        return ['vendor/base/007/text.lsrk','inputs.lsrk',name],projection.tests(check.lit)
    if name=='features.lsrk':
        import features
        return ['vendor/base/007/text.lsrk','directory.lsrk','fixtures.lsrk',name],features.tests(check.lit)
    if name=='assembly.lsrk':
        import assembly
        return (['vendor/base/007/text.lsrk','directory.lsrk','fixtures.lsrk','session.lsrk','features.lsrk',name],
                Path('oracle/features.lsrk').read_text()+assembly.tests(check.lit))
    if name=='staging.lsrk':
        import staging
        return (['vendor/base/007/text.lsrk','directory.lsrk','fixtures.lsrk','session.lsrk','features.lsrk','assembly.lsrk',name],
                Path('oracle/features.lsrk').read_text()+Path('oracle/assembly.lsrk').read_text()+staging.tests(check.lit))
    return legacy.inputs(name)

def prefix(files):
    world=projection.world() if files[-1]=='manifest.lsrk' else ''
    return world+'\n'.join(Path(path).read_text() for path in files[:-1])+'\n'

def identity(files,tests):
    digest=hashlib.sha256()
    for buf in [prefix(files).encode(),Path(files[-1]).read_bytes(),tests.encode(),
                Path(__file__).read_bytes(),Path('oracle/wasm.js').read_bytes()]:
        digest.update(len(buf).to_bytes(8,'little'))
        digest.update(buf)
    return dict(pin=os.environ['K_PIN'],sha256=digest.hexdigest(),fast=True)

def stamp(name,body):
    files,tests=inputs(name)
    if name not in ('manifest.lsrk','features.lsrk','assembly.lsrk','staging.lsrk') and not body.get('fast'):
        previous=legacy.identity(files,tests)
        if previous=={k:body.get(k) for k in previous}: return previous
    return identity(files,tests)

def sweep(name):
    files,tests=inputs(name)
    stamp_before=identity(files,tests)
    n=tests.count('pub fn test_at_products_')
    assert files[-1]==name and n>0
    work=check.work
    target=work/(name+'.tsv')
    with tempfile.TemporaryDirectory(dir=work) as folder:
        d=Path(folder)
        shutil.copy(name,d)
        shutil.copy('oracle/wasm.js',d)
        (d/'prefix').write_text(prefix(files))
        (d/'tests').write_text('\n'+tests)
        (d/'exports').write_text('\n'+tests.replace('pub fn test_','@export_abi\npub fn test_'))
        start=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
               'if [ -n "$AT_SDKROOT" ]; then export SDKROOT="$AT_SDKROOT"; fi; ')
        fast=start+f'cat prefix {name} tests > replay.lsrk && "$LASER" test replay.lsrk --json'
        whole=fast+f' && cat prefix {name} exports > portable.lsrk && "$LASER" build portable.lsrk --release --lean --target=wasm32 --wasm-ld-arg=-zstack-size=2097152 -o test.wasm && node wasm.js test.wasm {n}'
        target.unlink(missing_ok=True)
        command=['kmutate',name,'--root','.','--jobs','2','--max','40','--fast',fast,'--run',whole,'--out',str(target)]
        with (work/(name+'.log')).open('w') as out:
            status=subprocess.run(command,cwd=d,stdout=out,stderr=subprocess.STDOUT)
        if status.returncode not in [0,1] or not target.exists(): raise RuntimeError(name+' sweep failed')
        assert identity(*inputs(name))==stamp_before
        Path('oracle/'+name+'.json').write_text(json.dumps(dict(stamp_before,output=target.read_text().splitlines()),indent=2)+'\n')
        print(name,status.returncode,flush=True)
        if status.returncode: raise ValueError('inspect surviving mutations for '+name)

if __name__=='__main__':
    for file in sys.argv[1:]: sweep(file)
