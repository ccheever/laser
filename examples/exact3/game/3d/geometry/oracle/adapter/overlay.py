"""Preserve the Rust public declarations and run their original clients."""
from pathlib import Path
import os,re

here=Path(__file__).resolve().parent

def install(src,entries):
    file=src/'shapes.rs'
    t=file.read_text()
    decl=t[t.index('/// One vertex'):t.index('impl Vertex {')]
    decl+=t[t.index('/// Geometry as data'):t.index('/// A ring of a shape')]
    formats={0x304:'Float32x3',0x10401:'Unorm8x4'}
    layout=[formats[int(word)] for kind,_,word in entries if kind=='vertex_format']
    assert len(layout)==3
    file.write_text('use exact_game_core::math::Vec3;\nuse exact_game_render_core::VertexFormat;\n'
        +'pub(crate) const LAYOUT:[VertexFormat;3]=['+','.join('VertexFormat::'+v for v in layout)+'];\n'
        +decl+(here/'shapes.rs').read_text())
    file=src/'arch/mod.rs'
    t=file.read_text()
    limit,=[v for kind,_,v in entries if kind=='height_limit']
    t=t[:t.index('#[derive(Clone, Copy, Debug)]\nenum HeightfieldError')]
    t=t.replace('MAX_HEIGHTFIELD_VERTICES: usize = 1_048_576;',f'MAX_HEIGHTFIELD_VERTICES: usize = {limit};')
    t=t[:t.index('pub(crate) fn ring_dir')]
    t=t[:t.index('pub(crate) fn check_segments')]+t[t.index('/// Pushes a flat-normal triangle'):]
    t=t.replace('use crate::shapes::{sizes as check_positive, Shape, Vertex};','use crate::shapes::{Shape, Vertex};')
    t=t.replace('use exact_game_core::math::{floor, sin_cos, sqrt, Vec3};','use exact_game_core::math::Vec3;')
    t=t.replace('use std::collections::BTreeMap;', '').replace('use std::f32::consts::PI;', '')
    file.write_text(t+(here/'height.rs').read_text())
    org=src/'arch/organic.rs'
    text=org.read_text()
    ribbon=text[text.index('fn transport_vec'):text.index('impl Shape {')]
    ribbon+='impl Shape {\n'+text[text.index('    pub fn ribbon('):]
    org.write_text('use super::{check_bounded_positive,push_quad,push_tri};\n'
        +'use crate::shapes::Shape;\nuse exact_game_core::math::{Vec3,sqrt};\n'
        +ribbon+'\n'+(here/'organic.rs').read_text())
    (src/'arch/architectural.rs').write_text((here/'architectural.rs').read_text())
    return ['shapes.rs','arch/mod.rs','arch/architectural.rs','arch/organic.rs']

def scenes(run,work,game):
    trace=work/'geometry-entries.tsv'
    os.environ['G3_GEOMETRY_ENTRIES']=str(trace)
    try:
        output=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                   '--','shapes::','arch_heightfield::','arch::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_GEOMETRY_ENTRIES']
    matches=re.findall(r'(?m)^test ((?:shapes|arch_heightfield|arch)::\w+)(?: - should panic)? \.\.\. ok$',output)
    entries={name:set() for name in matches}
    assert len(entries)==21 and ' ... ignored' not in output,matches
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert all(es for name,es in entries.items() if name.startswith('shapes::')),entries
    assert all(entries.values()),entries
    assert 'g3_shape_boulder' in entries['arch::boulder_is_closed_bounded_outward_and_deterministic']
    assert 'g3_shape_canopy' in entries['arch::canopy_has_upward_biased_normals_interior_ao_and_determinism']
    assert 'g3_shape_organic_plan' in entries['arch::seeded_invalid_organic_shape_inputs_fail_closed']
    active=entries['arch_heightfield::architectural_and_organic_shapes_validate_and_have_outward_winding']
    assert {'g3_shape_'+name for name in ('beveled_cuboid','wedge','gable_roof','arch','lathe','extrude_polygon','grass_tuft')}<=active
    for test,fn in [('oversized_bevel','arch'),('arch_shorter_than_radius','arch'),('degenerate_polygon','profile')]:
        assert 'g3_shape_'+fn+'_plan' in entries['arch_heightfield::seeded_'+test+'_is_refused']
    assert any({'g3_shape_heightfield','g3_shape_height_next','g3_shape_height_accept',
                'g3_shape_height_finish'}<=es for es in entries.values())
    assert any('g3_shape_try_heightfield_bounds' in es for es in entries.values())
    all_counts=entries['shapes::turned_primitives_close_at_every_segment_count']
    assert {'g3_shape_capsule','g3_shape_sphere','g3_shape_cylinder'}<=all_counts
    assert 'g3_shape_cuboid' in entries['shapes::every_primitive_is_closed_and_turns_out']
    return {t:sorted(entries[t]) for t in sorted(entries)}
