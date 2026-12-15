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

def admission(src,registry):
    file=src/'lamps.rs'
    stock=file.read_text()
    stock=stock.replace('use exact_game_core::math::{cos, Lerp};','use exact_game_core::math::Lerp;')
    stock=stock.replace('use exact_game_core::{components, Owner, ViewId};','use exact_game_core::{Owner, ViewId};')
    stock=stock[:stock.index('impl Lamp {')]+stock[stock.index('/// An unshadowed spot'):]
    stock=stock[:stock.index('impl Spot {')]+(here/'admit.rs').read_text()+registry+stock[stock.index('pub(crate) const CLASS:'):]
    stock=stock.replace('            self.sockets(),','            g3_native::g3_lamp_hooks(self.sockets(),true).unwrap()==2,')
    stock=stock.replace('assert!(!self.sockets(),','assert!(g3_native::g3_lamp_hooks(self.sockets(),false).unwrap()==1,')
    assert stock.count('g3_native::g3_lamp_hooks(')==2
    start=stock.index('        let lamps = c',stock.index('    fn sync(&mut self, c:'))
    stock=stock[:start]+'        let rows=admitted(c);\n'+stock[stock.index('        for (owner, part, value) in rows {',start):]
    stock=stock.replace('Some((lamp, cone)) => {','Some((lamp, cone, tint)) => {')
    start=stock.index('                    let colour = lamp.colour.map(')
    stock=stock[:start]+stock[stock.index('                    out.set(',start):]
    stock=stock.replace('u32::from_le_bytes([colour[0], colour[1], colour[2], 255])','tint')
    assert 'Some((lamp, cone, tint))' in stock and 'cos(outer)' not in stock
    file.write_text(stock)

def extras(run,work,game):
    import hashlib,os,re
    result={}
    for target,case in [('cluster_picture','room_with_close_spot_and_zero_range_lamp'),('suite','cluster_measure::frame_cpu')]:
        stream=work/(target+'-extra.bin')
        env=['env','G3_GRID_TRACE='+str(stream)]
        picture=work/'local-lights.ppm'
        if target=='cluster_picture': env.append('CLUSTER_PICTURE='+str(picture))
        log=run(*env,'cargo','test','--offline','--locked','--release','-p','exact-game-3d',
                '--test',target,'--',case,'--exact','--ignored','--test-threads=1',cwd=game,merged=True)
        assert 'test '+case+' ... ok' in log
        frames,selected,writes,total=map(int,run('./project',stream).split())
        result[case]=dict(frames=frames,selections=selected,writes=writes,bytes=total)
        if target=='cluster_picture':
            raw=picture.read_bytes()
            header=b'P6\n768 512\n255\n'
            assert raw.startswith(header) and len(raw)==len(header)+768*512*3
            result[case]['ppm_sha256']=hashlib.sha256(raw).hexdigest()
    entries=work/'lamp-entries.tsv'
    log=run('env','G3_CLUSTER_ENTRIES='+str(entries),'cargo','test','--offline','--locked',
            '-p','exact-game-3d','--lib','--','lamps::tests::','--test-threads=2',cwd=game,merged=True)
    tests=set(re.findall(r'(?m)^test (lamps::tests::\w+) \.\.\. ok$',log))
    hits={name:set() for name in tests}
    for line in entries.read_text().splitlines():
        name,entry=line.split('\t')
        hits[name].add(entry)
    assert len(tests)==8 and all(hits.values()),hits
    result['lamp_unit_tests']={name:sorted(hits[name]) for name in sorted(hits)}
    return result
