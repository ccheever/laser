"""Record exactly the inputs at successful declaration close in a scratch copy."""
from pathlib import Path
import os, shutil, struct, sys

if sys.argv[1] == "setup":
    shutil.copytree(os.environ["RUST_TREE"], "work", symlinks=True,
                    ignore=shutil.ignore_patterns(".git","target"))
    p=Path("work/contract/syntax/src/parser.rs")
    s=p.read_text()
    hook="match crate::normalize_vnext::normalize_merged(&mut file)"
    assert s.count(hook)==1
    p.write_text(s.replace(hook, r'''{
        use std::io::Write;
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = LOCK.lock().unwrap();
        let mut f=std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var("NORM_CAPTURE").unwrap()).unwrap();
        f.write_all(&self.tokens[0].span.source_id.to_le_bytes()).unwrap();
        f.write_all(&(self.source.len() as u32).to_le_bytes()).unwrap();
        f.write_all(self.source.as_bytes()).unwrap();
    }
    '''+hook))
else:
    samples=[]
    with open("capture.bin","rb") as f:
        while header:=f.read(8):
            sid,n=struct.unpack("<II",header)
            b=f.read(n)
            assert len(b)==n
            samples.append(header+b)
    assert samples
    Path("inputs.bin").write_bytes(b"".join(sorted(set(samples))))
    print("normalization calls",len(samples),"unique",len(set(samples)))
