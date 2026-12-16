"""Compose the geometry and source adapters around one immutable mesh loan."""
import importlib.util
from pathlib import Path

here = Path("mesh/oracle/adapter")
terrain = Path("terrain/oracle/adapter")


def replace(text, old, new):
    assert text.count(old)==1,old
    return text.replace(old,new)


def cut(text, begin, end, new):
    a=text.index(begin)
    return text[:a]+new+text[text.index(end,a):]


def native_mesh():
    bridge=(here/"seal.rs").read_text().replace("mesh_bridge","group_bridge")
    bridge=cut(bridge,"    fn project(store:","// The Rust trait","}\n")
    bridge=replace(bridge,"        let mut store = vec![0; k::p3_mesh_words", """
        Self::seal_words(src)
    }

    fn seal_words(src: Vec<u32>) -> Result<Self, StepError> {
        let (n, t) = (src[0], src[1]);
        let mut store = vec![0; k::p3_mesh_words""")
    return "\n".join([bridge[:bridge.index("    fn encode(")],
                       (here/"stream.rs").read_text(),(here/"view.rs").read_text()])


def install(src):
    spec=importlib.util.spec_from_file_location("geometry","geometry/oracle/project.py")
    geometry=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(geometry)
    geometry.install(src)
    d=src/"geometry"
    mesh=d/"mesh.rs"
    original=mesh.read_text()
    header=original[:original.index("const END")]
    tests=original[original.index('#[cfg(test)]\n#[path = "../../tests/unit/mesh_seals.rs"]'):]
    tests=cut(tests,"impl TriMesh3D",'#[path = "source_mesh.rs"]',"")
    mesh.write_text("\n".join([header,native_mesh(),
        (here/"admission.rs").read_text(), (here/"visits.rs").read_text(),tests]))

    source=d/"source_mesh.rs"
    s=source.read_text()
    transient=cut((terrain/"source.rs").read_text(),"        let mut mesh=",
                  "    pub(super) fn source_normal","        Ok(Self::transient(store))\n    }\n")
    source.write_text(transient+s[s.index("#[cfg(test)]"):])
    window=d/"mesh_window.rs"
    s=window.read_text()
    window.write_text((terrain/"window.rs").read_text()+s[s.index("impl Shapes3D {"):])

    mod=d/"mod.rs"
    s=cut(mod.read_text(),"pub(crate) fn source_contact(","pub(crate) fn sweep_patch(",
          (terrain/"contact.rs").read_text())
    s=cut(s,"        let meshes=(0..store[1])","\n    }\n}", """
        let mut views=vec![kg::P3MeshView::default();store[1] as usize];
        assert!(kg::p3_mesh_directory(&store,&mut views).unwrap());
        let store=Shared::new(store);
        let meshes=views.into_iter().map(|view|
            Shared::new(TriMesh3D::bind(store.clone(),view))
        ).collect();
        Self{hulls:Shared::new(hulls),meshes:Shared::new(meshes),store}""")
    s=replace(s,"    kg::P3ConvexFrame{tag,radius:0.,half:kv(V::ZERO),centre:kv(g.centre),x,y,z}", """
    let f=kg::P3ConvexFrame{tag,radius:0.,half:kv(V::ZERO),centre:kv(g.centre),x,y,z};
    if tag!=4 {return f;}
    let placed=kg::p3_mesh_placed_frame(&f,k_store(g)).unwrap();
    assert_eq!(placed.tag,4);
    placed""")
    assert s.count("poly::patch(result.patch)")==2
    s=s.replace("poly::patch(result.patch)","mesh_snapshot(result.patch,a,b)")
    s=replace(s,"    k_ranks: Vec<f32>,","")
    s=replace(s,"s.k_ranks.clear();","let mut winner=kg::p3_region_begin().unwrap();")
    s=replace(s,"for row in s.k_axes.chunks_exact(4).take(scan.count as usize){",
              "for (index,row) in s.k_axes.chunks_exact(4).take(scan.count as usize).enumerate(){")
    s=replace(s,"s.k_ranks.extend([gap,time]);",
              "kg::p3_region_offer(&mut winner,index as u32,gap,true,time).unwrap();")
    s=replace(s,"kg::p3_sweep_pick(","kg::p3_mesh_pick(")
    s=replace(s,"&s.k_axes,&s.k_ranks,","&s.k_axes,winner,")
    # Clamp provider loan growth to the ABI length on the final retry.
    s=replace(s,"let mut size=64;", "let mut size=64usize;")
    s=s.replace("0;size*4", "0;size.saturating_mul(4).min(u32::MAX as usize)")
    s=replace(s,"if result.code==8{size*=2;continue;}", """
            if result.code==8 {
                assert!(size<u32::MAX as usize);
                size=size.saturating_mul(2).min(u32::MAX as usize);
                continue;
            }""")
    s=replace(s,"(s.k_axes.len()*2).max(128)","(s.k_axes.len().saturating_mul(2)).clamp(128,u32::MAX as usize)")
    s=replace(s,"let n=(s.k_poly.len()/3*2).max(8);","let n=(s.k_poly.len()/3*2).clamp(8,u32::MAX as usize);")
    for text in ("poly","buffer","hits"):
        stride=8 if text=="hits" else 3
        s=replace(s,f"s.k_{text}.resize(n*{stride},0);",f"s.k_{text}.resize(n.saturating_mul({stride}).min(u32::MAX as usize),0);")
    mod.write_text(s+"\n"+(here/"snapshot.rs").read_text())

    # Retain the search owner's grant and witness callbacks. Feed each
    # returned grant to the shared accumulator until this sweep finishes.
    search=src/"ccd/search.rs"
    s=search.read_text()
    s=cut(s,"        let mut axis = p.n;","        // `share`","""
        let mut region_bound=group_bridge::p3_mesh_bound(
            group_bridge::GMV3{x:p.n.x,y:p.n.y,z:p.n.z},contact && advances<budget
        ).unwrap();
""")
    s=replace(s,"                            bound = Some(None);",
              "                            region_bound.state = 1;")
    s=cut(s,"                let dt = match grant(","            };\n        let travel", """
                let dt=grant(n,sigma,eps,share,region);
                group_bridge::p3_region_visit(&mut region_bound,dt.is_some(),
                    dt.unwrap_or_default(),n.x,n.y,n.z).unwrap();
""")
    s=replace(s,"        if bound.is_none() {","""
        let axis=V::new(region_bound.x,region_bound.y,region_bound.z);
        let bound=match region_bound.state {
            0=>None,1=>Some(None),2=>Some(Some(region_bound.time)),_=>unreachable!()
        };
        if bound.is_none() {""")
    search.write_text(s)
