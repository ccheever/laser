from pathlib import Path
folder=Path(__file__).resolve().parent
def read(name): return (folder/(name+'.rs')).read_text()

def observe(s):
    # Feed the actual disagreement routine a local, deterministic response.
    i=s.index('fn disagreements(')
    j=s.index('\n}',i)+2
    start=s.index('fn direction_control(')
    stop=s.index('\n}',start)+2
    direction=s[start:stop].replace('fn direction_control(', 'fn record_direction(').replace('&mut Browser','&mut Captured')
    pack=(folder.parents[1]/'styles/oracle/pack.rs').read_text().split('#[derive(Default)]')[0].replace('fn pack(', 'pub(super) fn pack(')
    helpers='mod packed { use crate::property; '+pack+'}\n'+read('controls')+direction
    return s+'\n'+helpers+'\n'+s[i:j].replace('fn disagreements(browser: &mut Browser','fn recorded(browser: &mut Fixture')+'\n'+read('observe')

modules={'computed.rs':read('fields')+read('record')+read('styles')+read('percent'),'observe.rs':observe}
