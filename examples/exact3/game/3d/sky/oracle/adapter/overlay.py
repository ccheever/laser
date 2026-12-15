"""Replace sky hooks only inside the disposable crate."""
from pathlib import Path
import re,os,shutil
here=Path(__file__).resolve().parent

def install(src,registry,entries):
    def listing(kind):
        reg=registry([('look',key,name) for k,key,name in entries if k==kind])
        return reg.replace('mod bridge; mod values_data;','').replace('g3_native::g3_list(', 'g3_native::g3_'+kind+'_list(')
    path=src/'bounce.rs'
    s=path.read_text()
    s=s[:s.index('components!')]+listing('bounce')+(here/'bounce.rs').read_text()+s[s.index('pub(crate) trait Bouncing'):]
    s=s[:s.index('impl Bouncing for State')]+(here/'bounce_state.rs').read_text()+s[s.index('#[cfg(test)]'):]
    s=s.replace('components, math::Vec3','math::Vec3').replace('#[cfg(not(exact_baked_shaders))]\nuse exact_game_core::data::{find, Replaced};','use g3_native as k;')
    path.write_text(s)
    return ['bounce.rs']

def scenes(run,work,game):
    trace=work/'sky-entries.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_SKY_ENTRIES']=str(trace)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--lib','--','bounce::tests::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_SKY_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert len(entries)>=2 and all(entries.values())
    assert {'g3_bounce_encode','g3_bounce_text'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={k:sorted(v) for k,v in sorted(entries.items())})
