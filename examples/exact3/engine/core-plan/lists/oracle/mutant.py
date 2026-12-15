"""One disposable mutation, comparing all saved plan replies."""
import os,re,subprocess,tempfile,sys
from pathlib import Path
from source import source
from replay import suite
from traces import unpack
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    # Neither a pristine control nor a faulty variant may reuse another
    # compiler invocation's cache, even when kmutate runs two workers.
    cache=Path(tmp)/'cache'
    cache.mkdir()
    os.environ.update(LASER_CACHE_DIR=str(cache),TMPDIR=tmp)
    path=Path(tmp)/'lists.lsrk'
    if os.environ['FAULT']=='advice':
        from advice import advice_suite
        path.write_text(Path('advice.lsrk').read_text()+'\n'+advice_suite())
        sys.exit(subprocess.call([os.environ['LASER'],'test',path],cwd=tmp))
    if os.environ['FAULT']=='margin':
        path.write_text(source(margin=True)+suite())
        sys.exit(subprocess.call([os.environ['LASER'],'test',path],cwd=tmp))
    private=Path('oracle/private.lsrk').read_text()
    path.write_text(source()+private)
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--emit-abi','abi','--static-lib','abi/libcplists.a'],cwd=tmp,check=True,stdout=subprocess.DEVNULL)
    guards=re.findall(r'^pub fn (test_cp_\w+)\(\) -> u32:',private,re.M)
    assert guards and len(guards)==private.count('@export_abi')
    checks=''.join(f'\n    assert_eq!({g}(),Ok(0),"{g}");' for g in guards)
    code=Path('oracle/replay.rs').read_text()
    marker='    assert!(plans > 0 && replies > 0 && mismatches == 0);'
    assert code.count(marker)==1
    code=code.replace(marker,marker+checks)
    (Path(tmp)/'replay.rs').write_text(code)
    traces=Path(tmp)/'traces'
    traces.mkdir()
    for i,case in enumerate(unpack()):
        (traces/str(i)).write_bytes(case)
    subprocess.run(['rustc','--edition=2021','replay.rs','-L','abi','-lstatic=cplists'],cwd=tmp,check=True)
    sys.exit(subprocess.call(['./replay'],cwd=tmp,timeout=30))
