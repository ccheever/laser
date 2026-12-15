"""Install a producer bridge in the disposable workspace only."""
from pathlib import Path
import re,os
here=Path(__file__).resolve().parent
def install(src):
    p=src/'faults.rs'
    p.write_text(p.read_text().split('#[cfg(all(debug_assertions, not(exact_baked_shaders)))]')[0]+(here/'faults.rs').read_text())
    p=src/'producer.rs'
    s=p.read_text().replace('cfg!(debug_assertions) && self.faults & 1 << fault as u64 != 0','g3_native::g3_solids_fault(self.faults,fault as u32,cfg!(debug_assertions)).unwrap()')
    p.write_text(s)
    p=src/'producer_config.rs'
    p.write_text(p.read_text().replace('self.faults |= 1 << fault as u64;', 'self.faults=g3_native::g3_solids_inject(self.faults,fault as u32).unwrap();'))
    return ['faults.rs','producer.rs','producer_config.rs']

def scenes(run,work,game):
    trace=work/'producer-entries.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_PRODUCER_ENTRIES']=str(trace)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--','example::','steady::','overrides::','light::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_PRODUCER_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert len(entries)>=20 and all(entries.values()),[name for name,v in entries.items() if not v]
    assert {'g3_solids_fault','g3_solids_inject','g3_solids_fault_text'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={k:sorted(v) for k,v in sorted(entries.items())})
