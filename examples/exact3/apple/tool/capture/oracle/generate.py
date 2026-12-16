from workspace import original,work
from pathlib import Path
import subprocess

def generated():
    def part(file,a,b):
        text=(original/'apple/tool/src/build'/file).read_text().splitlines(keepends=True)
        return ''.join(text[a-1:b])
    source=Path('oracle/generate.rs').read_text()+part('captured_inputs.rs',3,7)+'mod checks { use super::*;'+part('captured_inputs.rs',1065,1090)+'} use checks::check_clock;\n'
    source+='\nmod sharing {use super::*;\n'+part('sharing.rs',4,38)+'\n}\n'
    (work/'generated.rs').write_text(source)
    cmd=['rustc','--edition=2021','-O','generated.rs','-L','.','-lstatic=capture','-o','generated']
    subprocess.run(cmd,cwd=work,check=True)
    count,lists=map(int,subprocess.check_output([work/"generated"],text=True).split())
    assert count>=1000000 and lists==1000000
    return dict(command=' '.join(cmd),calls=count,command_lists=lists,clock_traces=lists)

if __name__=='__main__': print(generated())
