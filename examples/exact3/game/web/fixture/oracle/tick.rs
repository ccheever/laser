include!(env!("TINY_ABI"));
fn main(){
    let checked=std::env::args().nth(1).unwrap()=="yes";
    std::panic::set_hook(Box::new(|_|{}));
    let mut total=0u32;
    for now in [0,1,4294967294,u64::MAX-1,u64::MAX] {
        for at in [0,1,2,u32::MAX as u64,u64::MAX] {
            let expected=std::panic::catch_unwind(||{
                if at==u32::MAX as u64 {1}
                else if at!=0 && now+1==at {2}
                else {0}
            }).unwrap_or(3);
            assert_eq!(ffi::gwf_tick_mode(now,at,checked).unwrap(),expected,"now={now},at={at}");
            total+=1;
        }
    }
    println!("{total}");
}
