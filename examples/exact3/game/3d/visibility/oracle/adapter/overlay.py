"""Install the K shape-order implementations and instrument the unmodified cases."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).resolve().parent

def install(src):
    file=src/'shape_order.rs'
    header=file.read_text().split('impl ShapeOrder for ()')[0]
    file.write_text(header+(here/'shape_order.rs').read_text())
    for name in ('culling.rs','panes.rs'):
        shutil.copy(here/name,src/name)
    return ['culling.rs','shape_order.rs','panes.rs']

def scenes(run,work,game):
    trace=work/'visibility-entries.tsv'
    os.environ['G3_VISIBILITY_ENTRIES']=str(trace)
    try:
        output=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--','culling::','phase::','flip::','windings::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_VISIBILITY_ENTRIES']
    matches=re.findall(r'(?m)^test ((?:culling|phase|flip|windings)::[\w:]+)(?: - should panic)? \.\.\. ok$',output)
    entries={name:set() for name in matches}
    assert len(entries)==40 and ' ... ignored' not in output,matches
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert 'g3_cull_cell' in entries['culling::cells_require_a_positive_finite_size']
    active=set().union(*entries.values())
    assert {'g3_culling_register','g3_culling_put','g3_culling_commit','g3_shape_order_put','g3_panes_declare'}<=active
    return {t:sorted(entries[t]) for t in sorted(entries)}
