from pathlib import Path

def install(src,skip=False):
    here=Path(__file__).resolve().parent/"adapter"
    d=src/"geometry"
    poly=(d/"poly.rs").read_text()
    poly=poly.replace("    faces: Vec<Vec<u32>>,","    store: Vec<u32>,\n    faces: Vec<Vec<u32>>,",1)
    poly=poly[:poly.index("impl ConvexHull3D {")]+(here/"seal.rs").read_text()+"\n"+poly[poly.index("const FACES:"):]
    poly=poly[:poly.index("/// Whether an edge axis")]+(here/"sat.rs").read_text()+"\n"+poly[poly.index('#[cfg(test)]\n#[path = "../../tests/unit/face_preference.rs"]'):]
    poly=poly.replace("let h = ConvexHull3D {","let h = ConvexHull3D {\n                    store: facet_store(&v,&faces,&normals,&edges,bb.min,bb.max),")
    (d/"poly.rs").write_text(poly)
    mod=d/"mod.rs"
    mod.write_text(mod.read_text().replace("    clip: Vec<V>,","    k_poly: Vec<u32>,\n    k_buffer: Vec<u32>,\n    k_hits: Vec<u32>,\n    clip: Vec<V>,"))
    rounded=(here/"rounded.rs").read_text()
    if skip:
        i=rounded.index("{",rounded.index("pub(super) fn against("))
        rounded=rounded[:i+1]+"\n    return Patch::default();"+rounded[i+1:]
    (d/"rounded.rs").write_text(rounded)
