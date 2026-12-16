"""Additional independent comparisons for observer-sensitive combinations."""
from pathlib import Path
from workspace import original,work
import subprocess
def more():
    path=original/'apple/tool/src/build'
    def lines(name,a,b):
        return ''.join((path/name).read_text().splitlines(True)[a-1:b])
    cases=Path('oracle/cases.rs').read_text()
    funcs=cases[cases.index('fn bit('):cases.index('fn fields(')]
    funcs=funcs[:funcs.index('    let mut cases')]+'    let cases=[114,3583,511,82,80];\n'+funcs[funcs.index('    for f in cases'):]
    funcs=funcs[:funcs.index('    for i in 0..3')]+'}\n'
    ref=Path('oracle/reference.rs').read_text()
    code=('use std::io::Write;\n'+lines('captured_inputs.rs',3,21)+'impl CapturedInputs {\n'+
          lines('captured_inputs.rs',58,389)+lines('swift_link.rs',1068,1076)+
          ref[ref.index('fn vector('):ref.index('fn paths(')]+funcs+
          'fn main() {links(&mut std::io::stdout());}\n')
    (work/'more.rs').write_text(code)
    subprocess.run(['rustc','--edition=2021','-Adead_code','more.rs','-o','more'],cwd=work,check=True)
    return subprocess.check_output([work/'more'],text=True)
if __name__=='__main__':Path('oracle/more.tsv').write_text(more())
