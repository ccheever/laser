from workspace import work,tree,tool
from pathlib import Path
import subprocess

def harvest():
    build=tool/'src/build.rs'
    orig=build.read_bytes()
    path=tool/'src/build/capture_reference.rs'
    path.write_text(Path('oracle/reference.rs').read_text()+'\n'+Path('oracle/cases.rs').read_text()+Path('oracle/clock.rs').read_text())
    cmd=['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','capture_reference::capture_reference']
    try:
        build.write_bytes(orig+b'\n#[cfg(test)]\nmod capture_reference;\n')
        with (work/'reference.log').open('w') as log:
            subprocess.run(cmd,cwd=tree,stdout=log,stderr=subprocess.STDOUT,check=True)
    finally:
        path.unlink()
        build.write_bytes(orig)
    return (work/'actual.tsv').read_text()

if __name__=='__main__': harvest()
