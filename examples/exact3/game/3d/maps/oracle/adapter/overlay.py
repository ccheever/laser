"""Rebind model draw requests only in the disposable adapter tree."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).resolve().parent

def install(src):
    path=src/'model_draw.rs'
    s=path.read_text()
    s=s[:s.index('fn material_text(')]+(here/'material.rs').read_text()+s[s.index('pub(super) fn report('):]
    s=s.replace('#[cfg(any(not(exact_baked_shaders), test))]\nuse exact_game_core::data::{self, Replaced};','')
    path.write_text(s)
    return ['model_draw.rs']

def scenes(run,work,game):
    trace=work/'maps-entries.tsv'
    os.environ['G3_MAPS_ENTRIES']=str(trace)
    trace.unlink(missing_ok=True)
    names=['material_maps::','model_cast_shadows::','sampling::','metal::','pipeline_counts::']
    def cargo(*args):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--',*args,*names,'--test-threads=2',cwd=game,merged=True)
    try:
        out=cargo()+cargo('--ignored')
    finally:
        del os.environ['G3_MAPS_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(any(t.startswith(prefix) for t in entries) for prefix in names)
    assert {'g3_model_draw_text'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)})
