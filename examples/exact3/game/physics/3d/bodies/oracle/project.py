from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
projections=("geometry","convex","mesh")
faults={"component_slot":"0","load_result":"Ok(Self::default())","shape_geometry":'Err(StepError::Invalid("body shape"))',"joint_row":'Err(StepError::Invalid("nonfinite scalar"))',
        "finite_spin":"Ok(V::ZERO)","forces":"Ok(Forces::default())","velocity":"Ok(Velocity::default())",
        "moment":"V::ZERO","angular_response":"V::ZERO","effective_mass":"Ok(Some(Mass::default()))","validate_inertia":"Ok(())","validate_mass":"Ok(())","automatic_mass":"Ok(Mass::default())",
        "inertia":"Ok([0.;6])","invert":"Ok([0.;6])","integrate_prescription":"Ok(pose)","read":'Err(StepError::Invalid("body"))',"sync":"()","dynamic":"false","moving_prescription":"false",
        "awake":"false","accelerate":"()","centre_offset":"V::ZERO","angular_component":"0.",
        "drift":"Ok(())","drift_along":"Ok(())"}

def install(src,skip=False):
    here=Path(__file__).resolve().parent/"adapter"
    spec=spec_from_file_location("geo_project","geometry/oracle/project.py")
    geometry=module_from_spec(spec)
    spec.loader.exec_module(geometry)
    geometry.install(src)
    mod=src/"geometry/mod.rs"
    mod.write_text(mod.read_text().replace("fn k_frame(","pub(super) fn k_frame(").replace("fn k_store(","pub(super) fn k_store("))
    s=mod.read_text()
    a=s.index("    pub(super) fn from_shape(")
    b=s.index("    pub fn child_reach(",a)
    shape=s[a:b].replace("fn from_shape(","fn authored_shape(").replace("kg::p3_from_shape(","kg::p3_body_shape(")
    shape=shape[:shape.index("        if result.status")]+ "        body::status(result.status)?;\n"+shape[shape.index("        let f=result.frame;"):]
    mod.write_text(s[:b]+shape+s[b:])
    turn=src/"tumble.rs"
    turn.write_text(turn.read_text().replace('    momentum: Option<Point>,','    pub(super) momentum: Option<Point>,',1))
    body=src/"body.rs"
    s=body.read_text()
    ext=s[s.index('#[path="probe.rs"]'):] if '#[path="probe.rs"]' in s else ''
    adapter=(here/"body.rs").read_text()
    mass=(here/"mass.rs").read_text()+(here/"author.rs").read_text()
    if skip:
        for name,value in faults.items():
            if name=="load_result":
                marker="        b.accept(result)?;"
                assert adapter.count(marker)==1
                adapter=adapter.replace(marker,'        if std::env::var("P3_FAULT").as_deref()==Ok("load_result"){return Ok(Self::default());}\n'+marker)
                continue
            if "fn "+name+"(" in mass:
                at=mass.index("{",mass.index("fn "+name+"("))+1
                mass=mass[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+value+';}'+mass[at:]
                continue
            at=adapter.index("{",adapter.index("fn "+name+"("))+1
            adapter=adapter[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+value+';}'+adapter[at:]
    authored=src/"authored.rs"
    a=authored.read_text()
    authored.write_text(a[:a.index("pub(super) fn finite_spin(")]+mass)
    body.write_text(s[:s.index("pub(crate) fn rigid_pose(")]+adapter+"\n"+ext)
suites=[
    ("author","3d",["--test","authoring","--test","kinematic","--test","tumble","--","--include-ignored","--test-threads=1"]),
    ("unit","3d",["--lib","--","--include-ignored","--test-threads=1","identical","tumble::","spatial_math","clamp_spin"]),
    ("hulls","hulls",["--","--test-threads=1"])]
