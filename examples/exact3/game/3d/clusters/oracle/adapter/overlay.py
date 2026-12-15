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
    stock=stock.replace('use exact_game_core::math::{cos, Lerp};','')
    stock=stock.replace('use exact_game_core::{components, Owner, ViewId};','use exact_game_core::{Owner, ViewId};')
    stock=stock[:stock.index('impl Lamp {')]+stock[stock.index('/// An unshadowed spot'):]
    stock=stock[:stock.index('impl Spot {')]+(here/'admit.rs').read_text()+registry+stock[stock.index('pub(crate) const CLASS:'):]
    stock=stock.replace('            self.sockets(),','            g3_native::g3_lamp_hooks(self.sockets(),true).unwrap()==2,')
    stock=stock.replace('assert!(!self.sockets(),','assert!(g3_native::g3_lamp_hooks(self.sockets(),false).unwrap()==1,')
    assert stock.count('g3_native::g3_lamp_hooks(')==2
    start=stock.index('    fn sync(&mut self, c:')
    stock=stock[:start]+stock[stock.index('    lamp_frame!(frame);',start):]
    stock=stock[:stock.index('type RowVal =')]+stock[stock.index('#[derive(Default)]'):]
    stock=stock[:stock.index('    rows: Vec<Option<')]+"""    bank: Vec<u32>,
    pool: Vec<u8>,
    loans: Vec<Option<(RowKey,FramePosePair)>>,
"""+stock[stock.index('    views: Vec<'):]
    i=stock.index('            let mut lights = Vec::with_capacity(self.live);')
    j=stock.index('                #[cfg(debug_assertions)]',i)
    stock=stock[:i]+"""            let mut lights = Vec::with_capacity(self.bank.get(1).copied().unwrap_or(0) as usize);
            for (i,loan) in self.loans.iter_mut().enumerate() {
                let slot=g3_native::g3_lamp_visit(&self.bank,i as u32,at.view.0).unwrap();
                if slot.key==0 {continue;}
                let ((scope,owner,part),cache)=loan.as_mut().unwrap();
                let row=&self.bank[slot.lamp as usize..];
                let lamp=&Lamp{colour:[row[0],row[1],row[2]].map(f32::from_bits),intensity:f32::from_bits(row[3]),range:f32::from_bits(row[4])};
                let cone=&[slot.outer,slot.inner].map(f32::from_bits);
"""+stock[j:]
    i=stock.index('macro_rules! frame_light {')
    j=stock.index('macro_rules! lamp_frame {',i)
    stock=stock[:i]+(here/'pose.rs').read_text()+'\n'+stock[j:]
    i=stock.index('            for (i,loan) in self.loans.iter_mut().enumerate()')
    stock=stock[:i]+"""            let mut tiles=Vec::new();
            let mut keys=Vec::new();
            for (key,pair) in &self.shadow_tiles {
                write_key(key,&mut tiles,&mut keys);
                tiles.extend(pair.map(f32::to_bits));
            }
"""+stock[i:]
    i=stock.index('                    if before != now')
    j=stock.index('                    let mut light = frame_light!',i)
    stock=stock[:i]+"""                    #[cfg(debug_assertions)]
                    let tick=self.seed==Some(ClusterFault::TickPose);
                    #[cfg(not(debug_assertions))]
                    let tick=false;
                    let pose=interpolate(before,now,at.phase,tick,out);
"""+stock[j:]
    i=stock.index('                    if !self.shadow_tiles.is_empty()')
    j=stock.index('                    lights.push(light);',i)
    stock=stock[:i]+"""                    let mut words=light.data.map(f32::to_bits);
                    assert!(g3_native::g3_lamp_tile(&mut self.bank,&mut self.pool,i as u32,&tiles,&keys,&mut words).unwrap());
                    light.data=words.map(f32::from_bits);
"""+stock[j:]
    stock=stock.replace('#[cfg(not(exact_baked_shaders))]\nuse exact_game_core::data::Replaced;', '')
    stock=stock.replace('use crate::clusters::{Grid, Light, CELLS};','use crate::clusters::{Grid, Light};')
    stock=stock.replace('pub(crate) const CLASS: u64 = 127;', '')
    stock=stock.replace('views: Vec<(ViewId, Grid)>,', 'views: Vec<Grid>, ids: Vec<u32>,')
    i=stock.index('pub(crate) static HOOKS:')
    j=stock.index('impl<M: crate::producer::models::Moving>',i)
    stock=stock[:i]+(here/'manager.rs').read_text()+stock[j:]
    stock=stock.replace('self.lamps.as_mut().expect("enable lamps").0.seed = Some(seed);',
        'let value=install_seed(self.lamps.is_some(),seed); self.lamps.as_mut().unwrap().0.seed=Some(value);')
    assert 'let value=install_seed(' in stock
    stock=stock.replace('l.0.work = ClusterWork::default();','l.0.work = counters(l.0.work,ClusterWork::default(),0,true);')
    stock=stock.replace('.map_or(ClusterWork::default(), |l| l.0.work)', '.map_or_else(|| counters(Default::default(),Default::default(),0,true), |l| l.0.work)')
    stock=stock.replace('            let mut tiles=', '            let plan=k::g3_lamp_plan(self.fault(),out.fresh()).unwrap();\n            let mut tiles=')
    i=stock.index('                #[cfg(debug_assertions)]\n                let again =')
    j=stock.index('                let pair = if again',i)
    stock=stock[:i]+"""                let again=plan&1!=0;
"""+stock[j:]
    i=stock.index('                    #[cfg(debug_assertions)]\n                    let tick=')
    j=stock.index('                    let pose=interpolate',i)
    stock=stock[:i]+"""                    let tick=plan&2!=0;
"""+stock[j:]
    i=stock.index('            if lights.len() > 256')
    j=stock.index('        }\n    };\n}\nimpl Lamps {',i)
    stock=stock[:i]+"""            let limit=k::g3_lamp_limit(lights.len().try_into().unwrap()).unwrap() as usize;
            if lights.len()>limit {
                crate::clusters::nearest(at,&mut lights);
                #[cfg(debug_assertions)]
                if lights.len()>limit {
                    eprintln!("local lights: {} past {limit}; reduce lights reaching this view",lights.len()-limit);
                }
                lights.truncate(limit);
            }
            let n=self.view_loan(at.view,false);
            self.views[n].update(at,lights,splits,out,plan&4!=0);
            #[cfg(debug_assertions)]
            {
                let extra=if plan&8!=0 {out.records()} else {0};
                for i in 0..extra { std::hint::black_box(i); }
                self.work=counters(self.work,self.views[n].work,u64::from(extra),false);
            }
"""+stock[j:]
    assert 'self.seed ==' not in stock and 'views: Vec<Grid>' in stock
    stock+=(here/'retain.rs').read_text()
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

def recordings(run,work,game):
    # Two tests record a shared fixture name. Run these observers in
    # series after the normal two-thread suite, without changing a test.
    import re
    directory=work/'device-records'
    raw=run('env','CLUSTER_REVISION_RECORD='+str(directory),
            'cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--',
            'cluster_slices::','cluster_revision::','--test-threads=1',cwd=game,merged=True)
    assert len(re.findall(r'(?m)^test cluster_(slices|revision)::.*? \.\.\. ok$',raw))==10
    return collect(directory,work/'device-frames.bin')

def collect(directory,stream):
    import json
    files={}
    with stream.open('wb') as out:
        for path in sorted(directory.glob('*.json')):
            rows=json.loads(path.read_text())
            files[path.stem]=len(rows)
            for row in rows:
                data=bytes.fromhex(row['frame'])
                assert len(bytes.fromhex(row['picture']))==33*33*4
                out.write(len(data).to_bytes(4,'little'))
                out.write(data)
    assert sorted(files.values())==[1,1,1,1,2,3,46,46,46]
    return files

def page(run,work,game):
    from clusters.oracle.driver import exports
    # Add just the upstream device team's typed pack/unpack traits in
    # the disposable workspace. Preserve stock Wire and encode, which
    # produce the example's independent output bytes.
    helpers=here.parent/'device'
    device=game.parent/'gpu/device/src'
    flat=(helpers/'flat.rs').read_text().split('pub fn encode<')[0]
    (device/'flat.rs').write_text(flat.replace('use gd_api::ffi as k;', ''))
    lib=device/'lib.rs'
    lib.write_text(lib.read_text()+'\npub mod flat;\n')
    wire=device/'wire.rs'
    anchor='impl crate::wire::Wire for $name {'
    a,b,c=wire.read_text().split(anchor)
    wire.write_text(a+(helpers/'record.in').read_text()+anchor+b+(helpers/'variants.in').read_text()+anchor+c)
    examples=game/'3d/examples'
    # Cargo auto-discovers every example source file. Keep the observed
    # Rust functions in an include fragment.
    (examples/'original_page.inc').write_text(exports(game/'3d/src'))
    (examples/'g3_local_page.rs').write_text((here/'page.rs').read_text().replace('original_page.rs','original_page.inc'))
    out=run('cargo','run','--release','--offline','--locked','-p','exact-game-3d','--example','g3_local_page','--',work/'device-frames.bin',cwd=game)
    frames,size,recipes,replayed=map(int,out.split())
    assert frames==2 and size>12 and recipes==5 and replayed==147
    return dict(frames=frames,bytes=size,cpu_comparisons=recipes,encoded_records=replayed)
