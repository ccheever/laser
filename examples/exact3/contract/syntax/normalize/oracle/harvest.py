"""Log the AST before the outer lexical refusal may discard the raw file."""
from pathlib import Path
import os, shutil, struct, sys
from adapter.marshal_ast import generate,here
from adapter.ids import ids
if sys.argv[1] == "setup":
    shutil.copytree(os.environ["RUST_TREE"], "work", symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    src=Path("work/contract/syntax/src")
    (src/'norm_log.rs').write_text('#![allow(dead_code,unused)]\n'+generate(True)+ids()+
        (here/'wire_io.rs').read_text()+r'''
pub(crate) fn capture(file:&File){
    use std::io::Write;
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let mut w=Input::default();
    file.write(&mut w);
    let b=w.packed();
    let _guard=LOCK.lock().unwrap();
    let mut f=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var("NORM_CAPTURE").unwrap()).unwrap();
    f.write_all(&u32::try_from(b.len()).unwrap().to_le_bytes()).unwrap();
    f.write_all(&b).unwrap();
}''')
    with (src/'lib.rs').open('a') as f:f.write('\nmod norm_log;\n')
    p=src/'normalize_vnext.rs'
    s=p.read_text()
    i=s.index('{',s.index('pub fn normalize_merged'))+1
    p.write_text(s[:i]+'\n    crate::norm_log::capture(file);'+s[i:])
else:
    samples=set()
    calls=0
    with open('capture.bin','rb') as f:
        while h:=f.read(4):
            n,=struct.unpack('<I',h)
            b=f.read(n)
            assert len(b)==n
            samples.add(b)
            calls+=1
    assert samples
    with open("inputs.bin","wb") as f:
        for b in sorted(samples):f.write(b)
    Path('codec.rs').write_text(generate(False)+ids()+(here/'wire_io.rs').read_text())
    print('normalization calls',calls,'distinct projected trees',len(samples))
