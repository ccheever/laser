thread_local! {static LOAN:std::cell::Cell<[u32;1]>=const{std::cell::Cell::new([0])};}
fn request(op:u32,saved:u32)->u32{
    let mut state=LOAN.get();
    let reply=laser_forma::forma_trace(op,saved,&mut state).unwrap();
    LOAN.set(state);
    reply
}
/// Record the selections and reads of checks on this thread for the call.
pub fn traced<T>(f:impl FnOnce()->T)->T{
    struct Restore(u32);
    impl Drop for Restore{fn drop(&mut self){request(2,self.0);}}
    let _guard=Restore(request(1,0));
    f()
}
pub(crate) fn on()->bool{request(0,0)!=0}
