"""Run the copied implementation against committed outputs."""
import os,subprocess as sp,sys,json,tempfile,shutil
from pathlib import Path
from check import replay,laser
import harvest,source

def trial(name,tmp):
    if name=='zero_owner':
        (tmp/'zero.lsrk').write_text(source.zero_source()+Path('zero_owner.lsrk').read_text())
        shutil.copy('oracle/zero_probe.rs',tmp)
        sp.run([laser,'build','zero.lsrk','--owner','CpWindowsZeroes','--symbol-prefix','cp_CpWindowsZeroes_','--release','--lean','--emit-abi','abi','--static-lib','abi/libzero.a'],cwd=tmp,check=True)
        sp.run(['rustc','--edition=2021','zero_probe.rs','-L','abi','-lstatic=zero'],cwd=tmp,check=True)
        sp.run(['./zero_probe'],cwd=tmp,check=True)
        return
    if name=='owner':
        (tmp/'mount.lsrk').write_text(Path('generations.lsrk').read_text()+Path('owner.lsrk').read_text())
        shutil.copy('oracle/probe.rs',tmp)
        sp.run([laser,'build','mount.lsrk','--owner','CpWindowsMounts','--symbol-prefix','cp_CpWindowsMounts_','--release','--lean','--emit-abi','abi','--static-lib','abi/libmount.a'],cwd=tmp,check=True)
        sp.run(['rustc','--edition=2021','probe.rs','-L','abi','-lstatic=mount'],cwd=tmp,check=True)
        sp.run(['./probe'],cwd=tmp,check=True)
        return
    if name=='generations':
        text=Path('generations.lsrk').read_text()+replay(Path('oracle/vectors.txt').read_text())
    elif name=='scroll':
        text=source.source()+harvest.scroll_suite()
    elif name=='zeroes':
        text=source.zero_source()+harvest.zero_suite()
    elif name in ('bands','providers'):
        text=source.index_source()+harvest.suite(True)
    else:
        text=source.source()+harvest.suite(False)+Path('oracle/private.lsrk').read_text()
    path=tmp/'mutant.lsrk'
    path.write_text(text)
    p=sp.run([laser,'test',path,'--json','--pilot-fuel','200000000'],stdout=sp.PIPE)
    if p.returncode:
        print(p.stdout[-1500:])
        sys.exit(1)
    report=json.loads(p.stdout)
    assert report['ok'] and report['passed'] and report['entries'][0]['status']=='complete'

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        trial(sys.argv[1],Path(tmp))
