"""Replay only the fixed vectors that exercise the file under mutation."""
from pathlib import Path as P
import os,re,sys,subprocess,tempfile

def suite(unit):
    text='\n'.join(P(p).read_text() for p in (unit+'.lsrk','oracle/'+unit+'.lsrk'))
    imports,text=text.split('\n',1)
    deps=[p for p in P('order').read_text().split() if p.startswith('vendor/')]
    text=imports+'\n'+'\n'.join(P(p).read_text() for p in deps)+'\n'+text
    fixed=P('oracle/private.lsrk').read_text()
    text+=fixed[:fixed.index('pub fn test_vortex')]+fixed[fixed.index('pub fn test_shader'):fixed.index('pub fn test_sky_descriptor')]
    cases=re.findall(r'pub fn (test_\w+)\(\)',text)
    assert cases
    text+='\n@export_abi\npub fn replay() -> u32:\n'
    for i,f in enumerate(cases,1):
        text+=f'\tif not {f}(): return {i}\n'
    return text+'\treturn 0\n'

if __name__=='__main__':
    unit=sys.argv[1]
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        file=P(temp)/'fixed.lsrk'
        file.write_text(suite(unit))
        for dep in re.findall('from "(.+?)" import',file.read_text()):
            (file.parent/dep).write_bytes(P(dep).read_bytes())
        cmd=[os.environ['LASER']]
        if len(sys.argv)==2:
            result=subprocess.check_output(cmd+['run',file,'--entry','replay'],text=True)
            assert result.strip()=='0',result
        else:
            subprocess.run(cmd+['test',file],check=True)
