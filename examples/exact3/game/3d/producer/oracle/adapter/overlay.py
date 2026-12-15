"""Install a producer bridge in the disposable workspace only."""
from pathlib import Path
import re,os
here=Path(__file__).resolve().parent
def install(src):
    p=src/'faults.rs'
    p.write_text(p.read_text().split('#[cfg(all(debug_assertions, not(exact_baked_shaders)))]')[0]+(here/'faults.rs').read_text())
    p=src/'producer.rs'
    s=p.read_text()
    s=s[:s.index("/// An owner's parts")]+(src/'solid_parts.rs').read_text()+s[s.index("/// Word 1's bit for"):]
    s=s.replace('shapes: Vec<(Shape, Held)>,','shapes: Vec<((), Held)>,\n    vertices:Vec<u8>, indices:Vec<u32>, material_words:Vec<u32>,')
    s=s.replace('materials: Vec<(Material, Option<PayloadId>)>,','materials: Vec<Option<PayloadId>>,')
    s=s.replace('shapes: Vec::new(),','shapes:Vec::new(),vertices:Vec::new(),indices:Vec::new(),material_words:Vec::new(),')
    s=s.replace('    fitted: u64,','    work:[u64;2],').replace('    visits: u64,','')
    s=s.replace('            fitted: 0,','            work:[0;2],').replace('            visits: 0,','')
    s=s.replace('    /// Material rows read to sync changed solids.','')
    s=s[:s.index('/// What a view')]+s[s.index('/// The producer that draws'):]
    s=s.replace('    fits: Vec<Fit>,','    fits: Vec<u32>,\n    control:[u32;11],').replace('            fits: Vec::new(),','            fits: vec![0],\n            control,')
    s=s.replace('        Solids {\n            shape_order:', '        let mut control=[0;11];\n        assert!(k::g3_solids_new(&mut control).unwrap());\n        Solids {\n            shape_order:').replace('draw_sky: true,','draw_sky:control[10]!=0,').replace('mip_grad_scale: 1.0,','mip_grad_scale:f32::from_bits(control[6]),').replace('anisotropy: 1,','anisotropy:control[7] as u8,')
    s=s.replace('self.drawn.is_none(),','k::g3_solids_open(self.drawn.is_some()).unwrap(),')
    s=s.replace('use crate::cascade::Parts;','use crate::cascade::Parts;\nuse g3_native as k;')
    s=s[:s.index("/// The handedness rule, run")]+(here/'rules.rs').read_text()+s[s.index('#[path = "faults.rs"]'):]
    s=s[:s.index('    /// Marks a pipeline lazy')]+(here/'core.rs').read_text()+s[s.index('\n}\n    };\n}\nsolids!'):s.index('/// The class a material')]
    p.write_text(s)
    p=src/'producer_config.rs'
    p.write_text((here/'config.rs').read_text()+p.read_text()[p.read_text().index('solids_config!((),'):])
    p=src/'shapes.rs'
    p.write_text(p.read_text().replace('    fn words(&self)', '    pub(crate) fn words(&self)'))
    p=src/'models.rs'
    s=p.read_text()
    s=s.replace('            shapes,','            shapes,vertices,indices,material_words,')
    s=s.replace('            fitted,','            work,').replace('            visits,','')
    assert s.count('            shape_order,\n')==2
    p.write_text(s.replace('            shape_order,\n','            shape_order,\n            control,\n'))
    (src/'producer_impl.rs').write_text((here/'schedule.rs').read_text())
    for name in ['shape_order.rs','culling.rs']:
        p=src/name
        p.write_text(p.read_text().replace('[(Shape, Held)]','[((), Held)]'))
    return ['shape_order.rs','culling.rs','faults.rs' ,'producer.rs','producer_config.rs','producer_impl.rs']

def scenes(run,work,game):
    trace=work/'producer-entries.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_PRODUCER_ENTRIES']=str(trace)
    def suite(release,filters,*extra):
        return run('cargo','test','--offline','--locked',*(['--release'] if release else []),
                   '-p','exact-game-3d','--test','suite','--',*filters,*extra,'--test-threads=2',cwd=game,merged=True)
    try:
        out=suite(False,['example::','steady::','overrides::','light::','cascades::','cover::',
                        'glossy::seeded_glossy_without','glossy::seeded_pair_fitted_to_the_old_edge_is_refused_in_the_shader',
                        'glossy::seeded_pair_clamped_term_by_term_is_refused_in_the_shader',
                        'lobe::seeded_lobe_changed','lobe::seeded_grazing_view'])
        out+=suite(True,['glossy::','lobe::'])
        out+=suite(True,['measure::','glossy::'],'--ignored')
    finally:
        del os.environ['G3_PRODUCER_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    # The seven pure numerical cases call no production Rust. Their
    # input grids are checked separately through K in the page client.
    numeric={
        'glossy::fit_the_glossy_pair','glossy::the_glossy_pair_is_within_its_bound_of_the_lobe_s_integral',
        'glossy::seeded_published_pair_is_refused','glossy::seeded_pair_fitted_to_the_old_edge_is_refused',
        'glossy::seeded_pair_clamped_term_by_term_is_refused','lobe::the_direct_term_keeps_energy',
        'lobe::seeded_one_angle_coupling_is_refused'}
    assert {t for t,v in entries.items() if not v}==numeric,sorted(t for t,v in entries.items() if not v)
    overlap={'cluster_measure::frame_cpu','model_measure::rigid_models_sync_and_frame'}
    assert overlap<=entries.keys() and len(entries.keys()-overlap)==68,sorted(entries)
    calls=set().union(*entries.values())
    assert {'g3_solids_fault','g3_solids_inject','g3_solids_fault_text','g3_solids_new','g3_solids_shape',
            'g3_solids_material','g3_solids_fit','g3_solids_publish_fit','g3_solids_register','g3_solids_frame',
            'g3_solids_sync','g3_solids_draw','g3_solids_batch','g3_solids_lights','g3_solids_payload'}<=calls,calls
    pin=run('bun','--version',cwd=game).strip()
    old=tuple(map(int,pin.split('.')[:3]))<(1,4,5)
    report=run('cargo','test','--offline','--locked','-p','exact-game-3d','--tests','--',
               '--exact','every_test_file_is_registered',cwd=game,merged=True,refuse=old)
    if old:
        assert f'Bun {pin} is older than the pinned Bun 1.4.5' in report and '1 failed' in report,report[-800:]
    else:
        assert 'test every_test_file_is_registered ... ok' in report
    return dict(passed=len(entries),entries={k:sorted(v) for k,v in sorted(entries.items())},
                numerical=sorted(numeric),also_in_other_groups=sorted(overlap),registration=dict(bun=pin,passed=not old),clients=pages(run,work,game))

def pages(run,work,game):
    import shutil
    root=game/'3d'
    raw=(root/'examples/lit3d_wasm.rs').read_text()
    program='fn reference(mode:u32)->Vec<u8>{\n    let mut bytes = Vec::new();\n    let frames:Vec<Frame>=match mode{\n'
    for mode,at in [(1,'let mut plain'),(2,'let mut solids')]:
        start=raw.index('let frames = {',raw.index(at)-38)+len('let frames = ')
        program+=str(mode)+'=>'+raw[start:raw.index('};',start)+1]+',\n'
    program+='0=>scene::frames(),_=>unreachable!()};\n'
    program+=raw[raw.index('    for frame in frames'):raw.index('    Box::leak')]+'out\n}\n'
    (root/'lit_reference.rs').write_text(program)
    glossy=(root/'tests/glossy.rs').read_text()
    lobe=(root/'tests/lobe.rs').read_text()
    angles=glossy[glossy.index('const FLOOR:'):glossy.index("/// The fit's grid")]
    grid=''.join(re.findall(r'(?m)^const (?:ROUGHNESS|VIEWS|SAMPLES):.*$',lobe))
    (root/'lighting_inputs.rs').write_text(angles+grid)
    loss=Path('clusters/oracle/slack.hex').read_text()
    (root/'loss.bin').write_bytes(bytes.fromhex(loss))
    shutil.copyfile(here/'page.rs',root/'g3_pages.rs')
    if 'name="g3_pages"' not in (root/'Cargo.toml').read_text():
        with (root/'Cargo.toml').open('a') as f:
            f.write('\n[[test]]\nname="g3_pages"\npath="g3_pages.rs"\n')
    trace=work/'lit-clients.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_PRODUCER_ENTRIES']=str(trace)
    try:
        out=run('cargo','test','--offline','--locked','--release','-p','exact-game-3d','--test','g3_pages','--','--nocapture','--test-threads=1',cwd=game,merged=True)
    finally:
        del os.environ['G3_PRODUCER_ENTRIES']
    entries={test for test,entry in (line.split('\t') for line in trace.read_text().splitlines()) if entry=='g3_solids_page'}
    counts={int(m):[int(n),int(size)] for m,n,size in re.findall(r'checked (\d+) (\d+) (\d+)',out)}
    assert len(counts)==3 and entries=={'ordinary','empty_clusters','linked_culling'},(counts,entries)
    glossy=int(re.search(r'glossy (\d+)',out)[1])
    energy=int(re.search(r'energy (\d+)',out)[1])
    assert glossy>6000 and energy==288
    assert 'test setup_digest ... ok' in out and 'test loss_envelope ... ok' in out
    return dict(pages=counts,glossy=glossy,energy=energy,slack_lights=185,slack_samples=3844,setup=True)
