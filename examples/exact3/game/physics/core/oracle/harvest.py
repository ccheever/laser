import re
from adapter.math import generate
def cases(tests,s):
    fixture=(tests/"admission.rs").read_text().split("#[test]")[1]
    fixture=fixture.replace("limits.scratch_bytes(","charge(&limits,")
    arithmetic=(tests/"unit/arithmetic.rs").read_text()
    source=arithmetic[arithmetic.index('#[test]'):]
    calls=''.join(name+'();' for name in re.findall(r'#\[test\]\s*fn (\w+)',source))
    fixture+='mod math{'+generate(True)+'}\nmod arithmetic{use super::math::*; use exact_game_math::{Pose,Vec2,Vec3};use exact_game_physics_core::StepError;\n'
    fixture+=source.replace('#[test]','')+'pub fn run(){'+calls+'}}'
    (s/"fixtures.rs").write_text(fixture)
    from adapter.settings import record
    data=(tests/"admission.rs").read_text().split("#[test]")[2:]
    content=''.join(x for x in data if 'fn work_counters' not in x)
    calls=''.join(name+'();' for name in re.findall(r'\nfn (\w+)\(\)',content))
    with (s/"fixtures.rs").open('a') as f:
        f.write(record()+content.replace('.validate(','.observed(')+'\nfn admit(){defaults();'+calls+'}\n')
    lanes=(tests/"unit/lanes.rs").read_text()
    with (s/"fixtures.rs").open('a') as f:
        f.write(lanes[lanes.index("const SPECIAL"):lanes.index("/// The same value")])
    batches=(tests/"unit/batches.rs").read_text()
    with (s/"fixtures.rs").open('a') as f:
        f.write('fn batches(){\n')
        for name,n,marker in [('a_stack',6,'let b = coloured'),('recolouring',31,'let mut b = coloured'),('columns','8*n','let mut b = Batches')]:
            part=batches.split('fn '+name,1)[1].split(marker,1)[0]
            part=part[part.index('let rows'):]
            f.write(('for n in [4usize,32]{' if name=='columns' else '{')+part+f'capture_rows({n},&rows);}}\n')
        f.write('capture_rows(0,&[]);}\n')
    sorts=(tests/"unit/sorts.rs").read_text()
    sorts=sorts.replace('use super::*;', 'use super::*;use exact_game_physics_core::boundary::*;')
    sorts=sorts.replace('sort_unique_pairs(&mut counted','crate::rows::ordered(&mut counted').replace('sort_unique_pairs(&mut items','crate::rows::ordered(&mut items')
    sorts=sorts.replace('counting_sort_indices(', 'crate::rows::indices(').replace('pair_bins(', 'crate::rows::bins(')
    calls=''.join(name+'();' for name in re.findall(r'#\[test\]\s*fn (\w+)',sorts))
    state=(tests/"state.rs").read_text()
    sample=state[state.index("fn key"):state.index("#[test]")]
    impact=state.split("#[test]")[1]
    invalid=state.split("#[test]")[2]
    # Use the actual malformed events, without building another derive macro.
    invalid=invalid[:invalid.index("#[derive")]+invalid[invalid.index("let valid ="):invalid.index("    assert_eq!")]
    invalid+='for e in invalid {let _=crate::rows::impacts(vec![e]);}\n}'
    impact=impact.replace("Impacts::new(","crate::rows::impacts(")
    with (s/"fixtures.rs").open('a') as f:
        f.write('mod sorts{'+sorts.replace('#[test]','')+'pub fn run(){'+calls+'}}')
        f.write('mod events{use super::*;use exact_game_data::{encode,decode};'+sample+impact+invalid)
        f.write('pub fn run(){impact_bytes_sort_by_absolute_time_then_manifold_and_coalesce_in_solver_order();seeded_invalid_impact_data_fails_at_build_and_load();}}')
    # The tiers include these private functions by path. Compile the pin's
    # bodies verbatim in the vector collector, inside an equivalent module.
    paths=(tests.parent/"src/tier_sweep_paths.rs").read_text()
    clamp=(tests.parent/"src/tier_sweep_paths_clamp.rs").read_text()
    with (s/"sweep.rs").open('w') as f:
        f.write('use exact_game_physics_core::{wide,PhysicsConfig};\n')
        f.write(clamp[clamp.index('#[derive',clamp.index('pub(super) struct Plane')-100):clamp.index('/// A plane may be reached')])
        f.write(clamp[clamp.index('struct Binding'):])
        f.write(paths[paths.index('pub(super) fn can_recheck'):paths.index('/// The held placement')])
        f.write(paths[paths.index('#[derive(Clone, Copy, PartialEq)]'):paths.index('/// Contacts on one plane')])
        f.write(paths[paths.index('fn grant('):paths.index('/// Over a short turn')])
        f.write(paths[paths.index('pub(super) struct ClosingFace'):paths.index('/// Rotation and recovery')])
        f.write('mod straight {use super::*;\n'+paths[paths.index('pub(super) fn straight_advance'):paths.index('impl Drift {',paths.index('pub(super) fn straight_advance'))]+'}\n')
        interior=clamp[clamp.index('back_substitute(&mut coefficients'):clamp.index('release(&mut active, k,')]
        f.write('fn transfer(active:&[Binding],mut coefficients:Vec<f64>,impulses:&mut [f64],enter:usize)->Option<usize>{'+interior+'Some(k)}')
    # Lift pure predicates without copying the oracle's answers into K.
    inputs=(tests.parent/"src/tier_inputs.rs").read_text()
    query=(tests.parent/"src/tier_query.rs").read_text()
    kin=(tests.parent/"src/tier_kinematic.rs").read_text()
    auth=(tests.parent/"src/tier_authoring.rs").read_text()
    with (s/'predicates.rs').open('w') as f:
        f.write('fn pose_same(p:&Proxy,now:Option<Transform>)->bool {')
        f.write(inputs[inputs.index('let now = now.map'):inputs.index('\n}',inputs.index('let now = now.map'))])
        f.write('fn visit(p:&Proxy,filter:QueryFilter,collider:Collider)->bool{')
        f.write(query[query.index('if collider.on'):query.index('let mut best:')].replace('return;','return false;')+'true}')
        f.write('fn moving(pose:Transform,target:KinematicTarget)->bool{')
        f.write(kin[kin.index('position(pose.0)'):kin.index('\n        }) {',kin.index('position(pose.0)'))]+'}')
        for name,start,end in [('material','def.material.friction.is_finite()',',\n        "body material"'),('coefficients','def.gravity_scale.is_finite()',',\n        "body coefficients"')]:
            a=auth.index(start)
            f.write('fn '+name+'(def:BodyDefinition<Vec3,Vec3,MassProps3D>)->bool{'+auth[a:auth.index(end,a)]+'}')
    # Deterministic sample clock. The private stage and pair counters are
    # read inside the original module, leaving arithmetic and ordering intact.
    profile=(tests.parent/'src/profile.rs').read_text()
    profile=profile[profile.index('    use std'):profile.index('\n}',profile.index('    use std'))]
    profile=profile.replace('use std::{collections::BTreeMap, time::Instant};','use std::collections::BTreeMap; struct Instant(u128); impl Instant{fn elapsed(&self)->Self{Self(self.0)}fn as_nanos(&self)->u128{self.0}}')
    (s/'profile.rs').write_text(profile)
    with (s/'held.rs').open('w') as f:
        f.write(paths[paths.index('pub(super) fn release_cluster'):paths.index('/// Measure the attachment')])
        f.write(clamp[clamp.index('#[derive',clamp.index('pub(in super::super) struct Loads')-90):clamp.index('impl Loads')].split('#[cfg')[0].replace('pub(in super::super)','pub(super)'))
        f.write(clamp[clamp.index('impl Drift {'):clamp.index('            if !planes.is_empty()')])
        f.write('self.result.push((roots.clone(),planes.clone()));}}}\n')
        f.write('fn fast(n:V,v:[V;2],inv:[f32;2])->(u32,[V;2]){')
        f.write(clamp[clamp.index('    let mass = (n * inv'):clamp.index('        && ids.into_iter()')].replace('return None;', 'return (2,[V::ZERO;2]);'))
        f.write('{(0,first)}else{(1,[V::ZERO;2])}}')
        f.write('fn domain(coordinate:f32,support:f32,rate:f32,h:f32,radius:f32)->(u32,u64){use exact_game_physics_core::*;')
        cut=paths[paths.index('let rate = f64::from(rate)'):paths.index('Err(StepError::SweepDomain')]
        f.write(cut.replace('return Ok(());','return (0,0);'))
        f.write('(match bound{SweepBound::Coordinate=>1,SweepBound::SupportCoordinate=>2,SweepBound::Rate=>3,SweepBound::SolidRadius=>4},value.to_bits())}')
    with (s/'turning.rs').open('w') as f:
        f.write('fn cells(clock:f32,elapsed:f32,end:f32,depth:f32,limit:f32,terminal:f64)->Result<f32,()>{let from=clock+elapsed;let initial=from;let at=|x:f32|Ok::<_,()>(x);let certify=|_:f32,z:f32,_:f32|(z<=limit,terminal,0.5f64);')
        start=paths.index('    let mut lo = from;',paths.index('fn turning_cells'))
        f.write(paths[start:paths.index('\n}',start)+2])
        f.write('fn terminal(from:f32,end:f32,error:f32,limit:f32,work:&mut u64)->Result<bool,()>{let at=|x:f32|Ok::<_,()>(x);let gap=|x:f32|if x<=limit{2f64}else{0.5};let terminal=end;')
        start=paths.index('    let mut room = gap(terminal)')
        f.write(paths[start:paths.index('\n}',start)+2].replace('#[cfg(test)]',''))
    text=(s/'turning.rs').read_text()
    (s/'terminal.rs').write_text(text[text.index('fn terminal('):])
