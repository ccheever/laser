#[allow(dead_code, unused_imports)]
mod registry { include!(env!("ANDROID_REGISTRY")); }
fn main() {
    let n: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut s=registry::host::Session::new(3).unwrap();
    for slot in 0..3 { s.create(slot).unwrap() }
    let mut stock = Vec::new();
    assert!(!s.issue(0,0).unwrap());
    for i in 1..=n {
        let address=i.wrapping_mul(0xb34293ada3216515);
        assert!(s.issue(0,address).unwrap());
        stock.push(address);
    }
    let mut order=0;
    for address in stock.drain(..) {
        assert_eq!(s.release_next(0).unwrap(),address,"release {order}");
        assert!(!s.issue(0,address).unwrap());
        order+=1;
    }
    assert_eq!(s.release_next(0).unwrap(),0);
    assert_eq!(s.release_next(0).unwrap(),0);
    assert!(!s.complete(1,true).unwrap());
    assert!(!s.stage(1,&[]).unwrap());
    assert!(!s.write(1,&mut []).unwrap());
    let mut loans=0;
    for i in 0..n {
        let data: Vec<_>=(0..(i%57)).map(|x| (x^i) as u8).collect();
        assert!(s.need_drain(1).unwrap());
        assert!(s.begin(1,data.len() as u64).unwrap());
        assert!(!s.need_drain(1).unwrap());
        assert!(!s.begin(1,0).unwrap());
        assert_eq!(s.length(1).unwrap(),data.len() as u64);
        assert!(!s.stage(1,&[0;58]).unwrap());
        assert!(s.stage(1,&data).unwrap());
        if !data.is_empty() {assert!(!s.stage(1,&data).unwrap());}
        assert!(!s.write(1,&mut [0;58]).unwrap());
        assert!(!s.complete(1,false).unwrap());
        let mut dst=vec![0;data.len()];
        assert!(s.write(1,&mut dst).unwrap());
        assert_eq!(data,dst,"drain {i}");
        assert!(s.complete(1,true).unwrap());
        assert_eq!(s.length(1).unwrap(),0);
        loans+=1;
    }
    for len in [i32::MAX as u64,1<<31,u32::MAX as u64,1<<32,u64::MAX] {
        assert_eq!(s.begin(2,len).unwrap(),i32::try_from(len).is_ok());
        assert!(!s.need_drain(2).unwrap());
        assert!(!s.complete(2,true).unwrap());
        assert_eq!(s.length(2).unwrap(),len);
        s.destroy(2).unwrap();
        s.create(2).unwrap();
    }
    println!("{{\"releases\":{order},\"retries\":{loans}}}");
}
