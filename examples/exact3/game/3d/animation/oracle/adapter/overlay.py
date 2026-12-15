from pathlib import Path
import os, re, shutil
here=Path(__file__).resolve().parent

def install(src):
    path=src/'animate_clock.rs'
    s=path.read_text()
    path.write_text(s[:s.index('impl ClockPair {')]+(here/'clock.rs').read_text()+'\n'+s[s.index('#[cfg(test)]'):])
    shutil.copyfile(here/'palette.rs',src/'palette_bytes.rs')
    return ['animate_clock.rs','palette_bytes.rs']

def scenes(run,work,game):
    trace=work/'animation-entries.tsv'
    os.environ['G3_ANIM_ENTRIES']=str(trace)
    def cargo(target,*args):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d',target[0],*target[1:],
                   '--',*args,'--test-threads=2',cwd=game,merged=True)
    names=['animated::','animation_blends::','animation_ticks::','animation_pixels::','animation_states::']
    paused='animation_states::a_moved_paused_owner_and_its_palette_use_the_same_frame_phase'
    def divergence(cwd):
        raw=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                '--','--ignored','--exact',paused,'--test-threads=1',cwd=cwd,merged=True,refuse=True)
        reason='assertion failed: !r.wants_frame(&sim, &v)'
        assert '3d/tests/animation_states.rs:299:9' in raw and reason in raw and '0 passed; 1 failed' in raw,raw[-1600:]
        return reason
    tree=Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE'])
    stock=divergence(tree/'game')
    trace.unlink(missing_ok=True)
    try:
        out=cargo(['--lib'],'clock::tests::')
        out+=cargo(['--test','suite'],*names)
        out+=cargo(['--test','suite'],'--ignored','--skip',paused,*names)
        adapter=divergence(game)
        assert stock==adapter
    finally:
        del os.environ['G3_ANIM_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    entries[paused]=set()
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert sum('clock::tests::' in t for t in entries)==2
    assert all(any(t.startswith(prefix) for t in entries) for prefix in names)
    assert {'g3_clock_pair_new','g3_clock_pair_set','g3_clock_pair_turn','g3_clock_pair_at','g3_clock_pair_flags','g3_clock_pair_key','g3_palette_encode'}<=set().union(*entries.values())
    failure=sorted(entries.pop(paused))
    assert failure
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)},
                known_failures=[dict(test=paused,stock=stock,adapter=adapter,entries=failure)])
