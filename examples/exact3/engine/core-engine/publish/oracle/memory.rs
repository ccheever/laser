// Only references from the scratch copy of the K object are renamed.
// SAFETY: Forward the original pointer and size to the system allocator.
extern "C" {
    fn malloc(size:usize)->*mut u8;
    fn realloc(ptr:*mut u8,size:usize)->*mut u8;
}
#[no_mangle]
unsafe extern "C" fn ce_count_malloc(size:usize)->*mut u8 {
    charge(size);
    unsafe {malloc(size)}
}
#[no_mangle]
unsafe extern "C" fn ce_count_realloc(ptr:*mut u8,size:usize)->*mut u8 {
    charge(size);
    unsafe {realloc(ptr,size)}
}
fn spill_control(){
    let mut session=publish_k::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    let mut header=[0u64;10];
    header[6]=4096;
    TOTAL.with(|x|x.set(Some((0,0))));
    assert!(session.retain(0,&header,&[1;4096],&[]).unwrap());
    let (calls,bytes)=TOTAL.with(|x|x.take().unwrap());
    assert!(calls>0 && bytes>=4096*8);
    println!("4096-word spill control {calls} {bytes}");
}
