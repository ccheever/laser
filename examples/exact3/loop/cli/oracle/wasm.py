import os,sys,tempfile
from pathlib import Path
from replay import samples,traces,responses,previous
from common import run,work,stage,replay,parser,root,laser

def test_source(source):
    return source.replace('from "types.lsrk" import ', 'from "types.lsrk" import LoTiming, ', 1)

def execute(folder,source,tests):
    if 'lo_cli_previous(' in tests: source=test_source(source)
    (folder/'fault.lsrk').write_text(source+'\n'+tests.replace('pub fn test_lo_cli_','@export_abi\npub fn test_lo_cli_'))
    run([laser,'build','fault.lsrk','--release','--lean','--target=wasm32','-o','check.wasm'],folder)
    count=int(run(['node',root/'oracle/wasm.js','check.wasm'],folder))
    assert count==tests.count('pub fn test_lo_cli_')
    return count

def vectors(file):
    base=''
    if file in ('rank','all'): base+=Path('oracle/rank_checks.lsrk').read_text()+replay(Path('oracle/rank.jsonl').read_text().splitlines())
    if file in ('parse','bytes','step','landing','finish','all'): base+=parser()
    if file in ('all','parse','step'): base+=Path('oracle/parse_checks.lsrk').read_text()
    if file in ("all","measure","step","bytes","edit"): base+=traces()
    for name in tuple(Path(p).stem for p in Path('order').read_text().splitlines() if p not in ('rank.lsrk','parse.lsrk')):
        p=Path("oracle/"+name+"_checks.lsrk")
        if file in (name,"all") and p.exists(): base+=p.read_text()
    if file in ('render','all','finish','bytes'): base+=responses()
    if file in ('historical','all'): base+=previous()+Path('oracle/historical_checks.lsrk').read_text()
    return base+samples(file)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        print(execute(folder,stage(folder),vectors(sys.argv[1])))
