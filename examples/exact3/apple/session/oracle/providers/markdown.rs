use std::{ffi::{CStr,CString},env};
#[path="mac_markdown.rs"] mod apple;
fn main(){
    let args=env::args().collect::<Vec<_>>();
    let text=args[1].as_bytes();
    let command=CString::new(args[2].as_str()).unwrap();
    let argument=CString::new(args[3].as_str()).unwrap();
    let a=args[4].parse().unwrap();
    let b=args[5].parse().unwrap();
    unsafe{
        let ptr=apple::exact_mac_markdown(text.as_ptr().cast(),text.len(),a,b,
            command.as_ptr(),argument.as_ptr());
        assert!(!ptr.is_null());
        print!("{}",CStr::from_ptr(ptr).to_str().unwrap());
        apple::exact_mac_markdown_free(ptr);
    }
}
