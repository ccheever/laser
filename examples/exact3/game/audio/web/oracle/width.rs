include!(env!("TINY_ABI"));
fn main(){
    let checked=std::env::args().nth(1).unwrap()=="yes";
    std::panic::set_hook(Box::new(|_|{}));
    let mut count=0;
    for length in [0u64,1,858993459,858993460,4294967295,4294967296,u64::MAX] {
        let expected=std::panic::catch_unwind(||5*(length as u32)).map(u64::from).unwrap_or(1u64<<32);
        assert_eq!(ffi::gaw_ledger(length,checked).unwrap(),expected);
        assert_eq!(ffi::gaw_abi_len(length).unwrap(),length as u32);
        count+=1;
    }
    println!("{count}");
}
