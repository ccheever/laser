from pathlib import Path
import re

folder=Path('engine/oracle')
def read(name):
    return (folder/(name+'.rs')).read_text()

def engine_tests(s):
    cases=re.findall(r'#\[test\]\s+fn (\w+)\(',s)
    assert cases and len(cases)==s.count('#[test]')
    return s.replace('#[test]','').replace('println!','let _=format!')+'\npub fn lc_all()->usize{let mut n=0;'+''.join(name+'(); n+=1;' for name in cases)+'n}\n'

def record(s):
    geo=Path('oracle/adapter/geometry.rs').read_text()
    return s.replace('fn project(', 'fn stock_project(')+'\n'+geo[geo.index('fn flags'):geo.index('pub type Frames')]+geo[geo.index('fn tape'):geo.index('fn difference')]+read('pack')+read('record')

modules={'engine.rs':record,'engine_tests.rs':engine_tests,'lines.rs':read('lines')}

def ranges(s):
    s=s.replace('fn legacy_ranges(', 'fn stock_ranges(').replace('#[test]\n    fn ','pub(super) fn ')
    return s+'\n'+read('ranges')+read('range_cases')
modules['lines_legacy.rs']=ranges
