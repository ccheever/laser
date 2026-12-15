from pathlib import Path

faults={
    "shape":"exact_game_data::Shape::Bool","encode":"()",
    "decode":"Err(exact_game_data::DecodeError::End{at:r.position()})",
    "probe_axis":"(false, V::ZERO,0.)","probe_better":"false","probe_seen":"false",
    "probe_reach":"0.","probe_screen":"false","probe_lookup":"[0;9]",
    "probe_simplex":"(Witness::default(),Vec::new())","probe_span":"p","probe_flip":"p",
    "clip_interval":"()", "spans_face":"false","core":"([V::ZERO;2],0.)",
    "closest":"V::ZERO","segments":"(V::ZERO,V::ZERO)","pair":"Patch::default()",
    "against":"Patch::default()", "sat_preferring":"Patch::default()",
    "plane":"()", "feature":"0", "reduce":"Patch::default()",
    "source_material":'Err(StepError::Invalid("triangle area"))',
    "seal":'Err(StepError::Invalid("closed hull"))',
}

def bypass(text,label):
    i=text.index("{",text.index("fn "+label+"("))
    seed='if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+faults[label]+';}'
    return text[:i+1]+seed+text[i+1:]

def install(src,skip=False):
    here=Path(__file__).resolve().parent/"adapter"
    d=src/"geometry"
    poly=(d/"poly.rs").read_text()
    poly=poly.replace("    faces: Vec<Vec<u32>>,","    store: Vec<u32>,\n    faces: Vec<Vec<u32>>,",1)
    poly=poly[:poly.index("impl Data for ConvexHull3D {")]+(here/"data.rs").read_text()+"\n"+(here/"seal.rs").read_text()+"\n"+(here/"views.rs").read_text()+"\n"+poly[poly.index("/// Among overlapping axes"):]
    poly=poly[:poly.index("/// Whether an edge axis")]+(here/"sat.rs").read_text()+"\n"+poly[poly.index('#[cfg(test)]\n#[path = "../../tests/unit/face_preference.rs"]'):]
    poly=poly[:poly.index("impl Geometry {\n    /// A finite facet")]+(here/"material.rs").read_text()
    if skip:
        poly=bypass(bypass(bypass(poly,"seal"),"sat_preferring"),"source_material")
    (d/"poly.rs").write_text(poly)
    mod=d/"mod.rs"
    mod.write_text(mod.read_text().replace("    clip: Vec<V>,","    k_poly: Vec<u32>,\n    k_buffer: Vec<u32>,\n    k_hits: Vec<u32>,\n    clip: Vec<V>,"))
    clip=(here/"clip.rs").read_text()
    rounded=(here/"rounded.rs").read_text()
    if skip:
        for name in faults:
            if name in ("shape","encode","decode","probe_axis","probe_reach","probe_screen","probe_lookup"):
                poly=bypass(poly,name)
                (d/"poly.rs").write_text(poly)
            elif name in ("plane","feature","reduce"):
                clip=bypass(clip,name)
            elif name not in ("seal","sat_preferring","source_material"):
                rounded=bypass(rounded,name)
        # Stop the seal fault after all independent seal cases. Later SAT
        # constructors unwrap valid hulls before submitting their queries.
        probe=d/"probe.rs"
        anchor="    for (j,(a,b)) in resting_pairs()"
        probe.write_text(probe.read_text().replace(
            'assert_eq!(saved.as_bytes(), &bytes[3..reader.position()]);',
            'if saved.as_bytes()!=&bytes[3..reader.position()]{emit_bytes(11,&[]);return;}'
        ).replace(anchor,
            '    if std::env::var("P3_FAULT").as_deref()==Ok("seal"){return;}\n'+anchor))
    (d/"rounded.rs").write_text(rounded)
    (d/"clip.rs").write_text(clip)

def generated(build,rust,run):
    import json
    import shutil
    args=rust()
    data=next(dep for dep in rust(True) if str(dep).startswith("exact_game_data="))
    shutil.copyfile("convex/oracle/generate.rs",build/"generate.rs")
    run(*args,"--extern",data,"--extern","group_bridge=libgroup_bridge.rlib","generate.rs","-o","generate")
    totals=json.loads(run("./generate"))
    assert sum(totals)>=1_000_000 and min(totals)>0
    return dict(zip(("accepted","end","invalid_count","invalid_hull"),totals))

suites=[
    ("face","3d",["--lib","--","--include-ignored","--test-threads=1","geometry::poly::face_preference_tests::"]),
    ("geometry","3d",["--test","geometry","--test","point_hull","--test","prism","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"]),
    ("corpus","3d",["--lib","--","--test-threads=1","geometry_corpus::"])]
