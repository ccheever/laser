#![allow(dead_code,unused_imports)]
#[derive(Debug)]
pub enum Failure { Internal(String) }
type Result<T> = std::result::Result<T,Failure>;
#[path="pure.rs"] mod k;

// Anonymous zero pages. Only touch the prefix. No 4 GiB physical allocation.
#[cfg(target_pointer_width="64")]
fn boundary(){
    use std::ffi::c_void;
    extern "C" {
        fn mmap(p:*mut c_void,len:usize,prot:i32,flags:i32,fd:i32,offset:i64)->*mut c_void;
        fn munmap(p:*mut c_void,len:usize)->i32;
    }
    let anon=if cfg!(target_os="macos"){0x1000}else{0x20};
    let len=1usize<<32;
    let prefix=b"# Symbols:\n0x1\t0\t[1] a\n";
    unsafe {
        let p=mmap(std::ptr::null_mut(),len,3,anon|2,-1,0);
        assert_ne!(p as isize,-1);
        let map=std::slice::from_raw_parts_mut(p as *mut u8,len);
        map[..prefix.len()].copy_from_slice(prefix);
        k::verify_link_map_order(map,&["a".to_owned()]).unwrap();
        k::verify_link_map_order(map,&[]).unwrap();
        assert_eq!(munmap(p,len),0);
    }
}
fn main(){
    #[cfg(target_pointer_width="64")]
    boundary();
}
