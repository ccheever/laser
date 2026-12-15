"""Rebind model draw requests only in the disposable adapter tree."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).resolve().parent

def install(src):
    path=src/'model_draw.rs'
    s=path.read_text()
    s=s[:s.index('fn material_text(')]+(here/'material.rs').read_text()+s[s.index('pub(super) fn report('):]
    s=s.replace('#[cfg(any(not(exact_baked_shaders), test))]\nuse exact_game_core::data::{self, Replaced};','')
    for moving in (False,True):
        start=s.index('pub(super) mod animated {') if moving else 0
        a=s.index('assert!(',s.index('let mut s = a.assets.0.borrow_mut();',start))
        end=s.index('pub(in crate::producer::models) fn draw' if moving else 'pub(super) fn draw',a)
        motion=s[s.index('let motion = a.motion.motion();',a):s.index('for kind in 0..4',a)] if moving else 'let mut pipeline=|p|r.pipeline(p);'
        body=(here/'register.rs').read_text().replace('MOTION',motion).replace('MOVING',str(moving).lower())
        body=body.replace('SOCKETS','a.motion.animation().borrow().sockets()' if moving else 'false')
        body=body.replace('SELECTION','r.records_selection()' if moving else 'false')
        body=body.replace('SHAPES','' if moving else 'solids.shape_order.models(&mut s,r);')
        s=s[:a]+body+s[end:]
    a=s.index('    for (i, &count)',s.index('fn register_pools('))
    s=s[:a]+(here/'pools.rs').read_text()+s[s.index('\n}',a)+2:]
    for moving in (False,True):
        start=s.index('pub(super) mod animated {') if moving else 0
        a=s.index('let ([sun, lit], colour)',start)
        end=s.index('\n    }' if moving else '\n}',a)+(6 if moving else 2)
        body=(here/'draw.rs').read_text().replace('MOVING',str(int(moving)))
        body=body.replace('ATLAS','u32::from(pass.name()==crate::local_shadows::ATLAS_NAME)' if moving else '0')
        body=body.replace('SOCKETS','a.motion.animation().borrow().sockets() as u32' if moving else '0')
        body=body.replace('SOCKET_BATCH','3=>(a.missing[slot],solids.drawn.as_ref().unwrap().solids),' if moving else '')
        pick="""let pipeline=if row[0]==3 {a.motion.animation().borrow().pick(pipeline,u64::MAX)}
                else {a.motion.motion().map_or(pipeline,|motion|motion.borrow().pick(pipeline,m.entry.handle))};"""
        s=s[:a]+body.replace('PICK',pick if moving else '')+s[end:]
    for moving in (False,True):
        a=s.index('out.each(|posed|',s.index('pub(super) mod animated {') if moving else 0)
        end=s.rindex('}') if moving else s.index('\n}',a)+2
        body=(here/'report.rs').read_text().replace('MOVING',str(moving).lower())
        report="""if op&4!=0 {
            if let Some(motion)=a.motion.motion() {
                if let Some(hit)=motion.borrow_mut().report(m.entry.handle,part,posed,at,view) {return hit}
            }
        }"""
        matrix="""if op&8!=0 {a.motion.animation().borrow_mut().light(at.0,posed.owner,at.1)} else {None}"""
        body=body.replace('REPORT',report if moving else '').replace('MATRIX',matrix if moving else 'None::<Option<exact_game_asset::skeleton::Matrix>>')
        s=s[:a]+body+s[end:]
    path.write_text(s)
    return ['model_draw.rs']

def scenes(run,work,game):
    trace=work/'maps-entries.tsv'
    os.environ['G3_MAPS_ENTRIES']=str(trace)
    trace.unlink(missing_ok=True)
    names=['material_maps::','model_cast_shadows::','sampling::','metal::','pipeline_counts::']
    os.environ['MODEL_MAPS_RECORD']=str(work)
    def cargo(*args):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--',*args,*names,'--skip','compressed_models::','--test-threads=2',cwd=game,merged=True)
    try:
        out=cargo()+cargo('--ignored')
    finally:
        del os.environ['G3_MAPS_ENTRIES'],os.environ['MODEL_MAPS_RECORD']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(any(t.startswith(prefix) for t in entries) for prefix in names)
    assert {'g3_model_draw_text'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)})

def extras(run,work,game):
    root=game/'3d'
    raw=(root/'examples/material_maps_wasm.rs').read_text()
    body=raw[raw.index('    let baked'):raw.index('    Box::leak')]
    bundle=(root/'tests/model_scene/bundle.rs').read_text().replace('#[cfg(target_arch = "wasm32")]','')
    reference='mod bundle {\n'+bundle+'\n}\nfn reference_material(data:&[u8])->Vec<u8>{\n'
    reference+=body.replace('include_bytes!(env!("MODEL_MAPS_ASSETS"))','data')+'out\n}\n'
    raw=(root/'examples/sampling_wasm.rs').read_text()
    body=raw[raw.index('    let frame'):raw.index('    Box::leak')]
    reference+='fn reference_sampling(seed:u8)->Vec<u8>{\n'+body.replace('sampling::','inputs::')+'out\n}\n'
    (root/'browser_reference.rs').write_text(reference)
    shutil.copyfile(here/'extra.rs',root/'g3_maps.rs')
    with (root/'Cargo.toml').open('a') as f:
        f.write('\n[[test]]\nname="g3_maps"\npath="g3_maps.rs"\n')
    trace=work/'map-clients.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_MAPS_ENTRIES']=str(trace)
    os.environ['G3_BAKED']=str(work)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','g3_maps',
                '--','--test-threads=1',cwd=game,merged=True)
    finally:
        del os.environ['G3_MAPS_ENTRIES'],os.environ['G3_BAKED']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+) \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert len(entries)==5 and 'g3_map_record' in entries['baked_frame']
    assert all({'g3_map_frame','g3_map_scene'}<=v for v in entries.values())
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)})
