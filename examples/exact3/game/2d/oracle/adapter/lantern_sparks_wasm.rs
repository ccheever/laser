fn request(entry:u32,value:u32)->[u32;3] {
    let mut r=[0;3];
    assert!(k::g2_lantern(entry,value,&mut r).unwrap());
    r
}
#[no_mangle]
pub extern "C" fn lantern_frames() -> u32 {
    let [op,_,_]=request(0,0);
    assert_eq!(op,1);
    packet(op,reading::encoded())
}
#[cfg(test)]
thread_local! {static READING:std::cell::RefCell<Option<Box<reading::Reading>>>=const{std::cell::RefCell::new(None)};}
#[no_mangle]
pub extern "C" fn lantern_prepare(tick: u32) -> *mut reading::Reading {
    let [2,t,_]=request(1,tick) else {unreachable!()};
    let state=Box::new(reading::prepare(t.into()));
    #[cfg(test)] {
        assert!(READING.replace(Some(state)).is_none());
        READING.with(|r| std::ptr::from_mut(r.borrow_mut().as_deref_mut().unwrap()))
    }
    #[cfg(not(test))] {Box::into_raw(state)}
}
#[no_mangle]
pub extern "C" fn lantern_measure(reading:&mut reading::Reading,repeats:u32) {
    let [3,n,_]=request(2,repeats) else {unreachable!()};
    reading::measure(reading,n);
}
#[no_mangle]
pub extern "C" fn lantern_report(tick:u32)->u64 {
    let [4,t,omit]=request(3,tick) else {unreachable!()};
    reading::report_digest(t.into(),omit!=0)
}
#[test]
fn lantern_page() {
    compare(lantern_frames(),reading::encoded());
    let ptr=lantern_prepare(41);
    let mut r=READING.take().unwrap();
    assert_eq!(ptr,std::ptr::from_mut(&mut *r));
    lantern_measure(&mut r,1);
    assert_eq!(lantern_report(41),reading::report_digest(41,false));
}
