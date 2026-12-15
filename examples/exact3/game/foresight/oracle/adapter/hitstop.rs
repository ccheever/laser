#[derive(Clone,Debug)]
pub struct HitstopPoseTracker([u32;14]);
fn words(p:Pose)->[u32;10] {
    let (t,q,s)=(p.translation,p.rotation,p.scale);
    [t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits)
}
impl Default for HitstopPoseTracker {
    fn default()->Self {Self::new()}
}
impl HitstopPoseTracker {
    pub fn new()->Self {
        let mut state=Self([0;14]);
        assert_eq!(port_ffi::fs_hitstop_new(&mut state.0).unwrap(),0);
        state
    }
    pub fn trigger(&mut self,p:Pose,n:u32,a:f32,g:f32){
        assert_eq!(port_ffi::fs_trigger(&mut self.0,&words(p),n,a.to_bits(),g.to_bits()).unwrap(),0);
    }
    pub fn is_active(&self)->bool {port_ffi::fs_active(&self.0).unwrap()}
    pub fn sample_frame(&mut self,p:Pose)->(Pose,f32){
        let mut data=words(p);
        let gain=port_ffi::fs_sample_frame(&mut self.0,&mut data).unwrap();
        let [a,b,c,x,y,z,w,d,e,f]=data.map(f32::from_bits);
        (Pose{translation:Vec3::new(a,b,c),rotation:exact_game_math::Quat{x,y,z,w},scale:Vec3::new(d,e,f)},f32::from_bits(gain))
    }
}
