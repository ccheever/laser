// Run the pinned System methods with recording host operations. No real
// libc allocation or pointer dereference occurs in these tests.
use std::alloc::Layout;
use std::ffi::c_void;
use std::cell::{Cell, RefCell};
thread_local! {
    static EVENTS: RefCell<Vec<[usize;3]>> = RefCell::new(vec![]);
    static SUCCEED: Cell<bool> = Cell::new(true);
}
fn event(op:usize, n:usize, a:usize) { EVENTS.with(|v| v.borrow_mut().push([op,n,a])); }
fn answer()->*mut c_void {
    if SUCCEED.get(){std::ptr::dangling_mut::<u8>().cast()}else{std::ptr::null_mut()}
}
fn malloc(n:usize)->*mut c_void { event(1,n,0); answer() }
fn calloc(count:usize,n:usize)->*mut c_void { assert_eq!(count,1); event(2,n,0); answer() }
fn realloc(_: *mut c_void,n:usize)->*mut c_void { event(3,n,0); answer() }
fn posix_memalign(out:&mut *mut c_void,a:usize,n:usize)->i32 {
    event(4,n,a); *out=answer(); if out.is_null(){12}else{0}
}
fn free(_: *mut c_void) { event(5,0,0); }
mod ptr {
    pub use std::ptr::null_mut;
    pub fn write_bytes(_: *mut u8, byte:u8, n:usize) { assert_eq!(byte,0); super::event(6,n,0); }
    pub fn copy_nonoverlapping(_: *mut u8,_: *mut u8,n:usize){super::event(7,n,0);}
}
pub fn replay(){
    assert_eq!(usize::BITS,64);
    let last=(1usize<<63)-32;
    for (op,size,align,next) in [
        (0,0,1,0),(0,1,16,0),(0,31,32,0),(0,0,64,0),
        (1,0,16,0),(1,127,8,0),(1,0,32,0),(1,33,64,0),
        (2,22,16,0),(2,33,32,0),
        (3,0,16,0),(3,15,8,17),(3,33,64,7),(3,9,32,30),
        (3,9,32,9),(3,9,32,0),(3,15,32,last),(3,15,32,last+1),
        (3,15,64,usize::MAX),(3,0,1usize<<63,1)
    ]{
        let layout=Layout::from_size_align(size,align).unwrap();
        for success in [true,false] {
            if !success && op==2 {continue;}
            SUCCEED.set(success);
            let old=std::ptr::dangling_mut::<u8>();
            let result=unsafe{match op {
                0=>System.alloc(layout), 1=>System.alloc_zeroed(layout),
                2=>{System.dealloc(old,layout);old}, _=>System.realloc(old,layout,next)
            }};
            event(if result.is_null(){9}else{8},0,0);
            EVENTS.with(|log|for (phase,row) in log.borrow_mut().drain(..).enumerate(){
                for (field,value) in row.iter().enumerate(){
                    case!(apple_session_allocator,value,op,size,align,next,phase,success,field);
                }
            });
        }
    }
}
