impl Walk {
    pub(crate) fn enter(&mut self,i:usize)->bool{
        let mut state=[self.depth as u32,self.deep.map_or(0,|v|v as u32+1)];
        let ok=laser_forma::forma_depth(2,i as u32,&mut state).unwrap();
        self.depth=state[0] as usize;
        self.deep=state[1].checked_sub(1).map(|v|v as usize);
        ok==1
    }
}
thread_local!{static LEVELS:std::cell::Cell<[u32;1]>=const{std::cell::Cell::new([0])};}
fn request(op:u32)->u32{
    let mut state=LEVELS.get();
    let reply=laser_forma::forma_depth(op,0,&mut state).unwrap();
    LEVELS.set(state);reply
}
pub(crate) struct Deeper(());
impl Drop for Deeper{fn drop(&mut self){request(0);}}
pub(crate) fn deeper()->Option<Deeper>{(request(1)==1).then(||Deeper(()))}
pub(crate) fn too_deep()->(&'static str,String){
    let mut dst=[0u8;256];
    let n=laser_forma::forma_too_deep(&mut dst).unwrap() as usize;
    let mut r=crate::check_wire::View(&dst[..n]);
    (r.id(),r.text())
}
pub(crate) fn preflight(d:&Design)->Vec<Diagnostic>{
    let s=crate::check_wire::design(d,&crate::Vocab::default());
    let mut dst=vec![0;256];
    loop {
        let len=laser_forma::forma_preflight(&s,&mut dst).unwrap();
        if len==u32::MAX{dst.resize(dst.len()*2,0);continue}
        let mut r=crate::check_wire::View(&dst[..len as usize]);
        let mut out=Vec::new();
        while !r.0.is_empty(){out.push(r.diagnostic())}
        return out
    }
}
