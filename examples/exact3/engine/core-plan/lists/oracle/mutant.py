"""One disposable mutation, comparing all saved plan replies."""
import os,subprocess,tempfile,sys
from pathlib import Path
from source import source
from replay import suite
from traces import unpack
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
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
    code=Path('oracle/replay.rs').read_text().replace('fn main() {','''fn main() {
    assert_eq!(test_cp_lists_dispatch(),Ok(0));
    assert_eq!(test_cp_lists_tables(),Ok(0));
    assert_eq!(test_cp_lists_slice_needles(),Ok(0));
    assert_eq!(test_cp_lists_request_boundaries(),Ok(0));
    assert_eq!(test_cp_lists_empty_length(),Ok(0));
    assert_eq!(test_cp_lists_query_guards(),Ok(0));''')
    (Path(tmp)/'replay.rs').write_text(code)
    traces=Path(tmp)/'traces'
    traces.mkdir()
    for i,case in enumerate(unpack()):
        (traces/str(i)).write_bytes(case)
    subprocess.run(['rustc','--edition=2021','replay.rs','-L','abi','-lstatic=cplists'],cwd=tmp,check=True)
    sys.exit(subprocess.call(['./replay'],cwd=tmp))
