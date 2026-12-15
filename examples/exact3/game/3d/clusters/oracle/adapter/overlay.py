"""Preserve the stock doctest source and public signatures in the K overlay."""
from pathlib import Path
here=Path(__file__).resolve().parent

def install(src):
    file=src/'lamps/illuminance.rs'
    stock=file.read_text()
    adapter=(here/'illuminance.rs').read_text()
    for typ in ('Lamp','Spot'):
        docs=stock.split('impl '+typ+' {\n')[1].split('    pub fn illuminance')[0]
        adapter=adapter.replace('    // '+typ.upper()+'_DOC\n',docs)
    file.write_text(adapter)
    grid=(here/'clusters.rs').read_text().replace('struct Grid {','struct Grid {\n    id:u32,')
    grid=grid.replace('state: bank(0),','id:NEXT_VIEW.fetch_add(1,Ordering::Relaxed), state: bank(0),')
    grid=grid.replace('let mut pos = 0;', 'self.observe(at,splits,force,&w); let mut pos = 0;')
    grid=grid.replace('*lights = order', 'observe_nearest(at,&flat,&order[..n as usize]); *lights = order')
    assert 'self.observe(' in grid and 'observe_nearest(' in grid and 'id:NEXT_VIEW' in grid
    (src/'clusters.rs').write_text(grid+'\n'+(here/'observe.rs').read_text())
    return ['lamps/illuminance.rs','clusters.rs']

def scenes(run,work,game):
    import os,re
    trace=work/'cluster-entries.tsv'
    stream=work/'cluster-stream.bin'
    names=['cluster_'+s for s in ('bounds','pixels','rank','reference','revision','slack','slices')]+['clusters']
    os.environ['G3_CLUSTER_ENTRIES']=str(trace)
    os.environ['G3_GRID_TRACE']=str(stream)
    try:
        result=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--',
                   *(n+'::' for n in names),'--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_CLUSTER_ENTRIES'],os.environ['G3_GRID_TRACE']
    tests=set(re.findall(r'(?m)^test (cluster\w*::\w+)(?: - should panic)? \.\.\. ok$',result))
    assert {t.split('::')[0] for t in tests}==set(names)
    assert ' ... ignored' not in result
    entries={name:set() for name in tests}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert any('g3_grid_update' in es for es in entries.values())
    assert any('g3_cluster_nearest' in es for es in entries.values())
    frames,selected,writes,total=map(int,run('./project',stream).split())
    assert frames and selected
    return dict(tests=len(tests),entries={t:sorted(entries[t]) for t in sorted(tests)},
                frames=frames,selections=selected,writes=writes,bytes=total)
