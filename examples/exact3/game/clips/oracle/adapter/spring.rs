use crate::laser_lane as k;
impl From<k::GcxSpring> for Spring {
    fn from(s:k::GcxSpring)->Self {
        Self{value:s.value,velocity:s.velocity,target:s.target,start:Tick(s.start),phase:s.phase,
             stiffness:s.stiffness,damping:s.damping,mass:s.mass}
    }
}
impl Spring {
    fn raw(&self)->k::GcxSpring {
        k::GcxSpring{value:self.value,velocity:self.velocity,target:self.target,start:self.start.0,
            phase:self.phase,stiffness:self.stiffness,damping:self.damping,mass:self.mass}
    }
    pub fn new(value:f32,stiffness:f32,damping:f32,mass:f32)->Self {
        k::gcx_spring_new(value,stiffness,damping,mass).unwrap().into()
    }
    fn why(&self,status:u32,hz:u32)->ClipError {
        let why=match status {
            826=>no::spring_finite(),827=>no::spring_rate(),828=>no::spring_stiffness(),
            829=>no::spring_mass(),830=>no::spring_damping(),831=>no::spring_swing(),
            832=>no::spring_speed(),833=>no::spring_turns(no::Scientific(k::gcx_turns(&self.raw(),hz).unwrap())),
            _=>unreachable!()
        };
        ClipError(no::spring(self.stiffness,self.damping,self.mass,hz,why))
    }
    pub fn check(&self,hz:u32)->Result<(),ClipError>{
        match k::gcx_check(&self.raw(),hz).unwrap(){0=>Ok(()),code=>Err(self.why(code,hz))}
    }
    fn answer(&self,r:k::GcxState,hz:u32)->(f32,f32){
        if r.status!=0 {self.why(r.status,hz).raise();}
        (r.value,r.velocity)
    }
    pub fn at(&self,now:Tick,phase:f32,hz:u32)->(f32,f32){
        self.answer(k::gcx_at(&self.raw(),now.0,phase,hz).unwrap(),hz)
    }
    #[cfg(debug_assertions)]
    pub fn at_seeded(&self,now:Tick,phase:f32,hz:u32,seed:Seeded)->(f32,f32){
        self.answer(k::gcx_at_seeded(&self.raw(),now.0,phase,hz,seed as u32).unwrap(),hz)
    }
    pub fn retarget(&mut self,now:Tick,phase:f32,target:f32,hz:u32){
        let mut raw=self.raw();
        let status=k::gcx_retarget(&mut raw,now.0,phase,target,hz).unwrap();
        if status!=0 {self.why(status,hz).raise();}
        *self=raw.into();
    }
}
