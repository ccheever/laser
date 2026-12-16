"""Run deterministic input streams directly against private stock functions."""
from pathlib import Path
import json,os,re,runpy,sys
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/'oracle'))
from run import run,commands,scratch,prepare
from integrate import flags_for

def check(count,only=None):
    before=len(commands)
    stage=prepare('stream')
    engine=stage/'text/engine/src'
    runpy.run_path(str(root/'oracle/stage.py'))['observe'](engine)
    with (engine/'items.rs').open('a') as f:
        f.write('''
#[cfg(test)]
impl Cell {
    pub(crate) fn te_test_slot(self, index:u32) -> engine_k::TeFlowSlot {
        engine_k::TeFlowSlot{index,byte:self.byte,packed:self.ch_and_tag}
    }
}
''')
    paths={'paint':'paint','fast':'paint/fast','align':'paint/alignment','pieces':'pieces','ends':'paint/ends'}
    for name,mod in paths.items():
        if only and name!=only: continue
        with (engine/'lines'/(mod+'.rs')).open('a') as f:
            f.write('\n#[cfg(test)]\n#[test]\nfn te_many_'+name+'(){\n')
            f.write((root/'oracle/many/common.rs').read_text())
            f.write((root/'oracle/many'/(name+'.rs')).read_text())
            f.write('\n eprintln!("checked '+name+' {}",done); assert_eq!(done,n);\n}\n')
    lib=flags_for(True)
    lib['RUSTFLAGS']+=f" --extern te_ink={scratch}/libte_ink.rlib"
    out=run('cargo','test','--offline','--locked','--release','--lib','-p','exact-text','te_many_','--',
            '--nocapture','--test-threads=1',cwd=stage,env=dict(os.environ,TE_COUNT=str(count),**lib))
    commands[-1]=commands[-1].replace('&& ',f'&& TE_COUNT={count} ')
    counts={k:int(v) for k,v in re.findall(r'checked (\w+) (\d+)',out)}
    assert set(counts)==({only} if only else set(paths)) and all(v==count for v in counts.values()),out[-1200:]
    print('generated',counts,flush=True)
    return dict(commands=commands[before:],counts=counts,seed='6a09e667f3bcc909')

if __name__=='__main__':
    check(4096,sys.argv[1] if len(sys.argv)>1 else None)
