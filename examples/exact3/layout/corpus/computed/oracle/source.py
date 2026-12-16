from pathlib import Path
folder=Path('computed/oracle')
def read(name): return (folder/(name+'.rs')).read_text()

def observe(s):
    # Feed the actual disagreement routine a local, deterministic response.
    i=s.index('fn disagreements(')
    j=s.index('\n}',i)+2
    return s+'\n'+s[i:j].replace('fn disagreements(browser: &mut Browser','fn recorded(browser: &mut Fixture')+'\n'+read('observe')

modules={'computed.rs':read('fields')+read('record')+read('styles')+read('percent'),'observe.rs':observe}
