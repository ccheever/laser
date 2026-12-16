"""Run the pinned scene's range helper and the UTF-8 stage on composed spans."""
import hashlib, json, os
from pathlib import Path as P
from run import run, source_code, work, rust, abi, laser

def check():
    code=source_code()
    assert code==(work/'publish.lsrk').read_text()
    scene=(rust/'scene/src/sides.rs').read_text()
    start=scene.index('pub(crate) fn range<')
    (work/'range.rs').write_text(scene[start:scene.index('\n}',start)+2]+'\n')
    assert 'String::from_utf8(b)' in scene
    lib=work/'libspans.rlib'
    common=['rustc','--edition=2021','-O','-Awarnings']
    run(*common,'--crate-type=rlib','--crate-name=publish_k',abi/'publish.rs',
        '-L',abi,'-lstatic=publish','-o',lib)
    run(*common,'oracle/spans.rs','--extern','publish_k='+str(lib),'-o',work/'spans')
    results=run(work/'spans').strip().splitlines()
    assert len(results)==2
    facts=dict(compiler=run(laser,'--version').strip(),sha256=hashlib.sha256(code.encode()).hexdigest(),
               rustc=run('rustc','--version').strip(),exact3=os.environ['EXACT3_PIN'])
    for name,line in zip(['ce_publish_text','retained_fold'],results):
        refused,accepted=map(int,line.split())
        assert refused>0 and accepted>0 and refused+accepted>=1_000_000
        facts[name]=dict(refused=refused,accepted=accepted)
        print(name,facts[name],flush=True)
    (work/'spans.json').write_text(json.dumps(facts,indent=2)+'\n')

if __name__=='__main__': check()
