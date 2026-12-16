fn known_text(op:u32,arg:u32,bits:u64,kind:u8,persist:bool)->Option<String> {
    let mut dst=[0;64];
    let n=lower_abi::web_lower_known(op,arg,bits,kind,persist,&mut dst).unwrap();
    (n!=0).then(||String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap())
}
