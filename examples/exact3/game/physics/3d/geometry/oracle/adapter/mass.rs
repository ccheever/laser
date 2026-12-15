use super::*;
pub(crate) struct VolumeMoment{
    pub volume:f32,
    pub centre:V,
    pub inertia:Mat3Sym,
}
impl Geometry{
    pub(crate) fn volume_moment(&self,scale:f32)->Option<VolumeMoment>{
        let r=kg::p3_geo_mass(&k_frame(self),k_store(self),scale).unwrap();
        let m=r.value;
        let a=m.inertia;
        r.present.then(||VolumeMoment{volume:m.volume,centre:rv(m.centre),inertia:[a.xx,a.yy,a.zz,a.xy,a.xz,a.yz]})
    }
}
