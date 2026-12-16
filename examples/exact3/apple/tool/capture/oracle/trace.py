from workspace import original,work
from pathlib import Path
import subprocess
def trace():
    rust=(original/'apple/tool/src/build/clipboard.rs').read_text()
    (work/'attach.rs').write_text(Path('oracle/attach.rs').read_text()+rust[rust.index('pub fn attach('):])
    subprocess.run(['rustc','--edition=2021','attach.rs','-o','attach'],cwd=work,check=True)
    return subprocess.check_output([work/'attach'],text=True)
if __name__=='__main__':Path('oracle/attach.tsv').write_text(trace())
