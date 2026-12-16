from importlib.util import spec_from_file_location,module_from_spec
from pathlib import Path

def provider(name,file):
    spec=spec_from_file_location(name,file)
    mod=module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod

projections=("convex","mesh")
faults={"sweep_regions":"false","seal":"Ok(Self::project_table(vec![0,0,3]))","shape":"gd::Shape::Bool","encode":"()","decode":"Err(gd::DecodeError::End{at:r.position()})","cluster_patch":"Patch::default()","covers":"false","query_triangles":"()","authored_support":"0.","support_plane":"0.","canonical":"0","front":"self.is_mesh().then_some(V::ZERO)","face_height":"0.",
        "capsule_travel":"None","arm":"V::ZERO","clamp_normal":"V::ZERO",
        "separating_axis":"V::ZERO","nearest":"None","contact":"Patch::default()",
        "from_shape":'Err(StepError::Invalid("shape reference"))',"attach":"()","place":"()",
        "bounds":"Aabb{min:V::ZERO,max:V::ZERO}","sweep_slop":"0.","child_reach":"(0.,0.)",
        "lowest":"0.","interior":"V::ZERO","turn":"0.","reach":"0.","len":"0",
        "cluster_intersects":"false","volume_moment":"None","query_core":"Convex::rounded(Vec::new(),0.)"}

def install(src,skip=False):
    if not skip: provider("geo_bank","geometry/oracle/bank.py").link()
    provider("convex_projection","convex/oracle/project.py").install(src)
    d=src/"geometry"
    provider("mesh_projection","mesh/oracle/integrate.py").install(d/"mesh.rs","group_bridge")
    # Project one requested item for the remaining typed clients.
    window=d/"mesh_window.rs"
    win=window.read_text()
    assert win.count("self.meshes.iter().map(|mesh| I::read(mesh))")==1
    window.write_text(win.replace("self.meshes.iter().map(|mesh| I::read(mesh))",
                                  "(0..self.count(2)).map(|i| I::read(&self.mesh(i)))"))
    probe=d/"probe.rs"
    if probe.is_file():
        import re
        code=probe.read_text()
        for field,name in (("hulls","hull"),("meshes","mesh")):
            code=re.sub(r"table\."+field+r"\[(\d+)\]", r"table."+name+r"(\1)",code)
        probe.write_text(code)
    here=Path(__file__).resolve().parent/"adapter"
    def body(file):
        text=(here/(file+".rs")).read_text()
        if skip:
            from routes import instrument
            text=instrument(file,text)
            if file=="parts":
                # Replace just mesh contact results, keeping other inputs live.
                at=text.index("    poly::patch(result.patch)")
                text=text[:at]+'    if std::env::var("P3_FAULT").as_deref()==Ok("cluster_patch") && (a.is_mesh() || b.is_mesh()){return Patch::default();}\n'+text[at:]
            for name,default in faults.items():
                if file=="query" and name!="query_core": continue
                if "fn "+name+"(" not in text: continue
                i=text.index("{",text.index("fn "+name+"("))+1
                seed='if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+default+';}'
                if name=="seal":
                    # The shared two-hull fixture is required by the other
                    # observers. Bypass only the independent table call.
                    seed=seed.replace("if std::env", "if meshes.len()==2 && std::env")
                text=text[:i]+seed+text[i:]
        return text
    for child in ("poly","mesh"):
        file=d/(child+".rs")
        file.write_text(file.read_text().replace("    fn project(store:", "    pub(super) fn project(store:").replace("    store: Vec<u32>,","    pub(super) store: Vec<u32>,"))
    p=d/"mod.rs"
    s=p.read_text()
    s=s[:s.index("#[derive(Clone, Debug, PartialEq, Data)]")]+body("tables")+s[s.index("#[derive(Clone)]\nenum Kind"):]
    p.write_text(s[:s.index("impl Geometry {")]+body("read")+body("frame")+s[s.index("#[derive(Clone, Copy)]\npub(crate) struct Part"):])
    s=p.read_text()
    for first,after in [
        ("    pub(crate) fn capsule_travel(","    pub(crate) fn is_mesh("),
        ("    /// The arm from a body","    /// The part's interior point"),
        ("    /// Face clipping selects","    pub(crate) fn face_height("),
        ("    /// A saved feature ordinal","}\n#[derive(Clone, Copy, Default)]\npub(crate) struct Witness"),
        ("    #[inline]\n    pub fn nearest(","}\n#[derive(Default)]\npub(crate) struct GeoScratch"),
        ("pub(crate) fn contact(","pub(crate) fn source_contact(")]:
        a=s.index(first)
        s=s[:a]+s[s.index(after,a):]
    s=s[:s.index("pub(crate) fn sweep_regions(")]+body("sweep")+s[s.index("#[cfg(physics_sweep_progress)]"):]
    s=s.replace("    k_poly: Vec<u32>,","    k_axes: Vec<u32>,\n    k_ranks: Vec<f32>,\n    k_poly: Vec<u32>,")
    p.write_text(s+"\n"+body("parts")+body("support")+body("mesh_contact"))
    p=d/"rounded.rs"
    s=p.read_text().replace("fn incoming(p:Patch)->k::P3Patch{",
        "fn incoming(p:Patch)->k::P3Patch{incoming_ref(&p)}\npub(super) fn incoming_ref(p:&Patch)->k::P3Patch{")
    p.write_text(s)
    (d/"mass.rs").write_text(body("mass"))
    p=d/"poly.rs"
    s=p.read_text()
    a=s.index("{",s.index("fn face_count("))
    p.write_text(s[:a+1]+"\n        k::p3_geo_faces(&k_frame(self),k_store(self)).unwrap() as usize\n"+s[s.index("    }\n    pub(super) fn face(",a):])
    p=d/"query_shapes.rs"
    s=p.read_text()
    p.write_text(s[:s.index("pub(crate) fn cast_shape")]+body("visit")+body("query")+s[s.index("#[cfg(all(test, debug_assertions))]"):])
    p=d/"mesh.rs"
    s=p.read_text()
    a=s.index("impl TriMesh3D {\n    /// Visits each triangle")
    b=s.index("#[cfg(test)]",a)
    p.write_text(s[:a]+body("triangles")+s[b:])
    # The transient terrain constructor creates a single cluster. Mirror
    # its bounds and nodes for placed queries in addition to the topology.
    p=d/"source_mesh.rs"
    s=p.read_text()
    p.write_text(s.replace("        Ok(mesh)", """        let s=&mut mesh.store;
        s[2]=mesh.clusters.len() as u32;
        s[3]=mesh.nodes.len() as u32;
        s[4]=mesh.plane_eps.to_bits();
        let xyz=|v:V|[v.x,v.y,v.z].map(f32::to_bits);
        s[5..8].copy_from_slice(&xyz(mesh.lo));
        s[8..11].copy_from_slice(&xyz(mesh.hi));
        let t=mesh.triangles.len();
        let at=12+4*mesh.vertices.len()+12*t;
        s.resize(at+5*t,0);
        let normals=11+3*mesh.vertices.len()+3*t;
        for (r,&n) in s[normals..].chunks_exact_mut(3).zip(&mesh.normals){r.copy_from_slice(&xyz(n));}
        s[at..at+mesh.clusters.len()].copy_from_slice(&mesh.clusters);
        s[at+t..at+t+mesh.representatives.len()].copy_from_slice(&mesh.representatives);
        for (r,&mask) in s[at+2*t..].iter_mut().zip(&mesh.interior){*r=u32::from(mask);}
        for (r,&span) in s[at+3*t..].chunks_exact_mut(2).zip(&mesh.spans){r.copy_from_slice(&span.map(f32::to_bits));}
        for node in &mesh.nodes {
            s.extend(xyz(node.lo));s.extend(xyz(node.hi));s.extend([node.end,node.triangle]);
        }
        Ok(mesh)"""))

def generated(build,rust,run):
    import json
    import shutil
    args=rust()
    data=next(dep for dep in rust(True) if str(dep).startswith("exact_game_data="))
    shutil.copyfile("geometry/oracle/retained/replay.rs",build/"replay.rs")
    shutil.copyfile("geometry/oracle/generate.rs",build/"generate.rs")
    run(*args,"--extern",data,"--extern","group_bridge=libgroup_bridge.rlib","generate.rs","-o","generate")
    totals=json.loads(run("./generate"))
    assert sum(totals)>=1_000_000 and min(totals)>0
    return dict(zip(("accepted","end","invalid_count","invalid_topology"),totals))

suites=[
    ("geometry","3d",["--test","geometry","--test","authoring","--test","queries","--test","point_hull","--test","prism","--","--include-ignored","--test-threads=1"]),
    ("edge","3d",["--lib","--","--include-ignored","--test-threads=1","edge_tests::","through_tests::"]),
    ("mesh","3d",["--lib","--","--include-ignored","--test-threads=1","seam_tests::","mesh_cost::","geometry_corpus::meshes::"]),
    ("surfaces","3d",["--test","mesh_saves","--test","interior_edges","--","--test-threads=1"]),
    ("sweep","3d",["--test","mesh_sweeps","--","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
