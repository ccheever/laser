"""Log the byte strings passed to the parser by all Rust test binaries.

The logging copy never produces answers. differential.rs gets those from
the unmodified release rlib.
"""
import os,shutil,struct,subprocess
from pathlib import Path
src=Path(os.environ['RUST_TREE'])
dest=Path.cwd()/'capture'
assert dest.resolve().is_relative_to(Path(os.environ["CARGO_TARGET_DIR"]).resolve())
shutil.copytree(src,dest,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
sink=Path.cwd()/'parser.inputs'
p=dest/'contract/syntax/src/parser/migration.rs'
new='''fn for_file(tokens: Vec<Token>, source: &'src str) -> Self {
        {
            use std::io::Write;
            let mut out=std::fs::OpenOptions::new().create(true).append(true)
                .open(std::env::var_os("CS_DECL_CAPTURE").unwrap()).unwrap();
            out.write_all(&u32::try_from(source.len()).expect("source exceeds capture format").to_le_bytes()).unwrap();
            out.write_all(source.as_bytes()).unwrap();
        }'''
s=p.read_text()
assert s.count(new.splitlines()[0])==1
p.write_text(s.replace(new.splitlines()[0],new))
with open('capture.log','w') as log:
    subprocess.run(['cargo','test','--offline','--locked','-p','contract-syntax','--','--test-threads=1'],
        cwd=dest,env=dict(os.environ,CS_DECL_CAPTURE=str(sink)),stdout=log,stderr=subprocess.STDOUT,check=True)
inputs=set()
raw=sink.read_bytes()
i=n=0
while i<len(raw):
    size,=struct.unpack_from('<I',raw,i)
    i+=4
    inputs.add(raw[i:i+size])
    i+=size
    n+=1
assert i==len(raw)
Path("harvest.bin").write_bytes(b"\0".join(sorted(inputs)))
print('harvest',n,'parser calls',len(inputs),'distinct',sum(map(len,inputs)),'bytes',max(map(len,inputs)),'longest')
