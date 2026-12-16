"""Inject one early return at a time in a scratch copy of the Rust ABI."""
from pathlib import Path
import re,shutil

def exercise(run,work,src,flags):
    here=Path(__file__).resolve().parent
    bindings=(work/'abi/g3.rs').read_text()
    # Inspect the compiled binding independently of the implementation list.
    # A new group or a newly exported helper must not escape the fault sweep.
    bound=set(re.findall(r'(?m)^pub fn (g3_\w+)\(',bindings))
    names=set()
    for sub in ('values','sun','clusters','effects','geometry','visibility','models','maps','sky','atlas','producer','animation','sockets'):
        for p in (here.parent/sub).glob('*.lsrk'):
            names.update(re.findall(r'(?m)^pub fn (g3_\w+)\(',p.read_text()))
    import seams
    exports={n for p in seams.modules() for n in re.findall(r'(?m)^pub fn (g3_\w+)\(',p.read_text())}
    assert exports==set(seams.seeds)|{'g3_motion_new','g3_animation_lower'}
    names.update(exports)
    assert bound==names,(bound-names,names-bound)
    local='pub fn g3_lamp_illuminance(' in bindings
    seen=set()
    def early(m):
        name=m[1]
        if name not in names: return m[0]
        seen.add(name)
        default={'g3_playing_new':'G3PlayingSlots {active:1,..Default::default()}',
                 'g3_motion_new':'G3MotionBook {hosts:1,..Default::default()}',
                 'g3_model_work_new':'G3ModelWork {batches:1,visits:0}',
                 'g3_model_look_default':'G3ModelFx {flags:1,..Default::default()}',
                 'g3_override_default':'G3Override {mask:1,..Default::default()}',
                 'g3_shadow_quality_default':'1',
                 'g3_shape_empty':'G3Shape {vertex_count:1,..Default::default()}',
                 'g3_fog_default':'G3Fog {base:1,..Default::default()}'}.get(name,'Default::default()')
        return m[0]+f'''
    if std::env::var("G3_BYPASS").as_deref()==Ok("{name}") {{
        eprintln!("early return {name}");
        return Ok({default});
    }}'''
    instrumented=re.sub(r'(?m)^pub fn (g3_\w+)\([^{]*?\{',early,bindings)
    assert seen==names and names,names-seen
    (work/'instrumented.rs').write_text(instrumented)
    bridge=(here/'adapter/bridge.rs').read_text()
    # Only use the transport conversions, never install impls on stock types.
    bridge=re.sub(r'(?ms)^pub\(crate\) (?:const )?fn from_\w+\(.*?^\}', '',bridge)
    (work/'bridge.rs').write_text(re.sub(r'(?ms)^impl Default for \w+ \{.*?^\}', '',bridge))
    probe=(here/'bypass.rs').read_text()
    probe=probe.replace('fn main() {','fn main() {\n    check_shared();')
    probe+='\n'+(here.parent/'shared/bypass.rs').read_text()
    if local:
        for name in ('projection','grid','nearest'):
            (work/(name+'.bin')).write_bytes(bytes.fromhex((here.parent/'clusters/oracle'/(name+'.hex')).read_text()))
        probe=probe.replace('fn main() {','fn main() {\n    check_lights(); check_grid(); check_admission();')
        probe+='\n'+(here.parent/'clusters/oracle/bypass.rs').read_text()
    if 'g3_glow_drawn' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_glow();')
        probe+='\n'+(here.parent/'effects/oracle/bypass.rs').read_text()
    if 'g3_shape_plane' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_geometry();')
        probe+='\n'+(here.parent/'geometry/oracle/bypass.rs').read_text()
    if 'g3_culling_commit' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_visibility();')
        probe+='\n'+(here.parent/'visibility/oracle/bypass.rs').read_text()
    if 'g3_model_arrival_step' in bindings:
        for name in ('scene','mesh','pixels','payload','socket','frames'):
            (work/(name+'.bin')).write_bytes(bytes.fromhex((here.parent/'models/oracle'/(name+'.hex')).read_text()))
    if 'g3_model_look_pack' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_models();')
        probe+='\n'+(here.parent/'models/oracle/bypass.rs').read_text()
    if 'g3_clock_pair_new' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_animation();')
        probe+='\n'+(here.parent/'animation/oracle/bypass.rs').read_text()
    if 'g3_at_joint_new' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_sockets();')
        probe+='\n'+(here.parent/'sockets/oracle/bypass.rs').read_text()
    if 'g3_model_draw_text' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_maps();')
        probe+='\n'+(here.parent/'maps/oracle/bypass.rs').read_text()
    if 'g3_bounce_encode' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_sky();')
        probe+='\n'+(here.parent/'sky/oracle/bypass.rs').read_text()
    if 'g3_atlas_config' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_atlas();')
        probe+='\n'+(here.parent/'atlas/oracle/bypass.rs').read_text()
    if 'g3_solids_fault' in bindings:
        probe=probe.replace('fn main() {','fn main() {\n    check_producer();')
        probe+='\n'+(here.parent/'producer/oracle/bypass.rs').read_text()
    (work/'bypass.rs').write_text(probe)
    shutil.copy(src/'encode.rs',work)
    for name in ['fits','plans','strings']:
        (work/(name+'.bin')).write_bytes(bytes.fromhex((here.parent/'sun/oracle'/(name+'.hex')).read_text()))
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','g3_native',
        'instrumented.rs','-Lnative=.','-lstatic=g3','-o','libinstrumented.rlib')
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,
        '--extern','g3_native=libinstrumented.rlib','bypass.rs','-o','bypass')
    run('./bypass')
    for name in sorted(names):
        report=run('env','G3_BYPASS='+name,'./bypass',refuse=True,merged=True)
        assert 'early return '+name in report and 'assertion' in report,report
    return len(names)
