use super::*;
impl Geometry {
    pub(crate) fn local_xz(&self,bound:Aabb,slop:f32)->[[f64;2];2]{
        let area=kg::P3Box{lo:kv(bound.min),hi:kv(bound.max)};
        let w=kg::p3_local_xz(&k_frame(self),k_store(self),&area,slop).unwrap();
        [[w.x0,w.x1],[w.z0,w.z1]]
    }
}
