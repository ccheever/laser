include!("abi/groups.rs");
fn sample(f: fn(&str)->u32) -> (u128,u32) {
    let words=["checkmark","chevron.forward","chevron.right","info.circle","", "chevron", "checkmark.circle"];
    let mut n=0;
    let start=std::time::Instant::now();
    for _ in 0..100000 {
        for s in words { n+=std::hint::black_box(f(std::hint::black_box(s))); }
    }
    (start.elapsed().as_nanos(),n)
}
fn main(){
    let k=|s:&str|cl_grouped_accessory(s.as_bytes()).unwrap();
    for i in 0..11 {
        let (r,l)=if i%2==0 {(sample(classify),sample(k))} else {let b=sample(k);(sample(classify),b)};
        let noise=sample(classify);
        assert_eq!((r.1,l.1,noise.1),(400000,400000,400000));
        println!("{} {} {}",r.0,l.0,noise.0);
    }
}
