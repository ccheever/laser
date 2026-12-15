#![allow(dead_code,unused_imports)]
#[derive(Debug)]
pub enum Failure { Internal(String) }
type Result<T> = std::result::Result<T,Failure>;
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
mod order_file;
#[path="pure.rs"] mod k;
fn message(e:Failure)->String{let Failure::Internal(s)=e;s}


// Anonymous zero pages. Only touch the prefix. No 4 GiB physical allocation.
#[cfg(target_pointer_width="64")]
fn boundary()->usize{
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
        len
    }
}
fn main(){
    #[cfg(target_pointer_width="64")]
    let bytes=boundary();
    #[cfg(not(target_pointer_width="64"))]
    let bytes=0;
    // Isolate the three input lengths. At this reduced ABI limit, exercise
    // limit-1, limit and limit+1 without populating multiple GiB of strings.
    let mut edges=0;
    let mut state=[0u64;7];
    state[0]=u32::MAX as u64-1;
    assert_eq!(k::at_ordering_window(b"123456789012",b"",b"",false,true,true,1,&mut state).unwrap(),3);
    assert!(state[0]>u32::MAX as u64);
    for n in [31,32,33] {
        let mut map=b"# Symbols:\n0x0\t\t]a\n".to_vec();
        map.resize(n,b' ');
        let pool=vec!["a".repeat(15),"\0\u{1}".repeat(7)+"a","b".repeat(n-30)];
        for (data,names) in [(&map[..],vec!["a".into()]),(b"" as &[u8],pool),
                              (b"# Symbols:\n0x0\t\t]\n",vec![String::new();n-16])] {
            let r=order_file::verify_link_map_order(data,&names).map_err(message);
            assert_eq!(r,k::project(data,&names,32).map_err(message));
            edges+=1;
        }
    }
    let mut shapes=vec![];
    for (n,lines) in [(100_000,100_000),(1_000_000,1_000),(1_000_000,10_000)]{
        use std::io::Write;
        let mut map=b"# Symbols:\n".to_vec();
        for i in 0..lines{writeln!(&mut map,"0x{i:x}\t0\t[1] a").unwrap()}
        let names=vec!["a".to_owned();n];
        let r=order_file::verify_link_map_order(&map,&names).map_err(message);
        assert!(r.is_ok());
        assert_eq!(r,k::verify_link_map_order(&map,&names).map_err(message));
        let mut d=[0;4];
        assert_eq!(k::at_verify_link_map_order(&map,b"a",&[0,1].repeat(n),&mut d).unwrap(),0);
        assert_eq!(d[3],1);
        shapes.push([n,lines,d[3] as usize]);
    }
    println!("{{\"sparse_bytes\":{bytes},\"projection_edges\":{edges},\"requests_lines_distinct\":{shapes:?}}}");
}
