"""Lift the two original constructors without the test world's registration."""
def fixtures(crate):
    source=(crate/"tests/common/query_shapes.rs").read_text()
    i=source.index("    let vertices =",source.index("pub fn install_shapes("))
    j=source.index("    w.insert_resource(",i)
    return """
fn fixture()->(ConvexHull3D,TriMesh3D){
    use crate as physics;
    use exact_game_math::Vec3;
""" + source[i:j] + """
    (hull,triangle)
}
"""
