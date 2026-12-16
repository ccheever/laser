mod k {include!("abi/measure.rs");}
include!("round.rs");
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut cases=0;
    let checked=std::panic::catch_unwind(||std::hint::black_box(u64::MAX)*2).is_err();
    for step in [0,1,1024,4096,16384,u64::MAX]{
        for bytes in [0,1,1023,1024,16384,u64::MAX-16384,u64::MAX-1,u64::MAX]{
            let rust=std::panic::catch_unwind(||round(bytes,step));
            let mut dst=[777];
            let code=k::at_measure_round_checked(bytes,step,checked,&mut dst).unwrap();
            match rust{
                Ok(v)=>assert_eq!((code,dst[0]),(0,v)),
                Err(_)=>assert_eq!((code,dst[0]),(if step==0{1}else{2},777))
            }
            cases+=1;
        }
    }
    println!("{cases} {checked}");
}
