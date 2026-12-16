include!(env!("TINY_ABI"));
include!("rust_diff.rs");
fn main(){
    let checked=std::env::args().nth(1).unwrap()=="yes";
    std::panic::set_hook(Box::new(|_|{}));
    let mut seed=0xacce551bu32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let mut counts=[0u32;3];
    let n=std::env::var("N").unwrap().parse::<u32>().unwrap();
    for i in 0..n{
        let mut a=[0u8;64];
        for v in &mut a{*v=(next()>>24) as u8;}
        let mut b=a;
        for _ in 0..(next()>>28){let at=(next()>>26) as usize;b[at]^=(next()>>16) as u8;}
        let (w,h,x,y)=match i%1024{
            0=>(u32::MAX,u32::MAX,4,4),
            1=>(1<<30,1,0,0),
            2=>(3,0x15555556,8,8),
            3=>(0,u32::MAX,0,0),
            4=>(1073741823,1,0,0),
            _=>{let w=(next()>>30)+1;let h=(next()>>30)+1;let l=(w*h*4) as usize;
                (w,h,if i%9==0{l-1}else{l},if i%7==0{l-1}else{l})}
        };
        let (a,b)=(&a[..x],&b[..y]);
        let d=ffi::gnp_compare(a,b,w,h,checked).unwrap();
        match std::panic::catch_unwind(||rust_diff(a,b,w,h)) {
            Ok(r)=>{assert_eq!(r,d,"case {i} {w} {h} {a:?} {b:?}");counts[d.valid as usize]+=1}
            Err(_)=>{assert!(d.overflow,"case {i} {w} {h}");counts[2]+=1}
        }
    }
    println!("{} {} {}",counts[0],counts[1],counts[2]);
}
