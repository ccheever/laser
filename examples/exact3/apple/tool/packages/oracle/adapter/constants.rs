include!("abi/packages.rs");
fn main() {
    for (kind,name) in ["NATIVE_VIEW_HOOKS","WORKER","HEADER","HOST","VIEW_ONLY_ACK"].iter().enumerate() {
        let size=-ffi::at_packages_fragment(kind as u8,&mut []).unwrap();
        let mut data=vec![0;size as usize];
        assert_eq!(ffi::at_packages_fragment(kind as u8,&mut data).unwrap(),size);
        let visibility=if kind==3 {"pub(super)"} else {"pub"};
        println!("{visibility} const {name}: &str = {:?};",String::from_utf8(data).unwrap());
    }
}
