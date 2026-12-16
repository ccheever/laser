"""Small Wasm replay for the changed families. Full runs also run this stage."""
import os, re, subprocess, sys
from pathlib import Path
import regressions

name=sys.argv[1]
def functions(path,names):
    blocks=re.split(r'(?=^(?:pub )?fn )',Path(path).read_text().replace('@export_abi\n',''),flags=re.M)
    return '\n'.join(next(block for block in blocks if re.match(r'(?:pub )?fn '+fn+r'\(',block)) for fn in names)

if name=='forest':
    import program
    helpers=program.source(document=False).split('// Default (core)',1)[0]
    helpers='\n'.join(line for line in helpers.splitlines() if not line.startswith('from ') or 'base_validate' in line)
    private=''
elif name=='offsets':
    helpers='from "json.lsrk" import base_unquote\nfrom "pull.lsrk" import base_pull\n'
    private='@export_abi\n'+functions('oracle/private.lsrk',['test_apple_offset_loans'])
elif name=='paint':
    helpers=functions('vendor/scene/read.lsrk',['scene_item'])+functions('forest.lsrk',
        ['apple_snapshot_child','apple_snapshot_up','apple_snapshot_walk'])
    private=''
else:
    raise ValueError(name)
source='\n'.join([helpers,Path(name+'.lsrk').read_text(),regressions.tests(name),private])
if name=='offsets':
    # A nonterminal pull consumes at least one byte. Allow one extra
    # call for EOF or error. Mutants ignoring either must fail finitely.
    loop='\twhile true:'
    assert source.count(loop)==1
    source=source.replace(loop,'\tvar pulls: u64=0\n'+loop+
        '\n\t\tif pulls>as_u64(src.len): return 36\n\t\tpulls+=1')
Path('exercise.lsrk').write_text(source)
subprocess.run([os.environ['LASER'],'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','exercise.wasm'],check=True)
count=int(subprocess.check_output(['node','wasm.js','exercise.wasm'],text=True))
assert count==source.count('pub fn test_apple_')
if len(sys.argv)>2:
    subprocess.run([sys.executable,'-B','oracle/mutant.py',name],check=True)
    subprocess.run([os.environ['LASER'],'test','exercise.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000'],check=True)
