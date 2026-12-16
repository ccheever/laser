"""Exercise allocation refusal by changing only the test owner's byte budget."""
import os, subprocess, tempfile, shutil
from pathlib import Path

def limited_directory():
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)
        source=Path('directory.lsrk').read_text()
        storage='live: Arena[CdLive]=arena_new(0)'
        assert source.count(storage)==1
        (root/'directory.lsrk').write_text(source.replace(storage,storage.replace('(0)','(256)')))
        shutil.copyfile('index_types.lsrk',root/'index_types.lsrk')
        subprocess.run([os.environ['LASER'],'build',root/'directory.lsrk','--owner','CdDirectory',
                        '--release','--lean','--emit-abi',root/'abi','--static-lib',root/'libdirectory.a'],check=True)
        (root/'budget.rs').write_text('''include!("abi/directory.rs");
fn main(){
    let mut s=host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let row=[0;16];
    assert_eq!(s.reserve_live(0,1),Ok(true));
    assert_eq!(s.put_live(0,&row),Ok(true));
    assert_eq!(s.reserve_live(0,10),Ok(false));
    assert_eq!(s.live_len(0),Ok(1));
    let mut dst=[1;16];
    assert_eq!(s.get_live(0,&row[..11],&mut dst),Ok(true));
    assert_eq!(dst,row);
    s.destroy(0).unwrap();
}
''')
        subprocess.run(['rustc','--edition=2021',root/'budget.rs','-L',root,'-lstatic=directory',
                        '-o',root/'budget'],check=True)
        subprocess.run([root/'budget'],check=True)
