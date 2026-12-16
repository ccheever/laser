#[allow(dead_code,unused_imports)]
#[path="workerabi/worker.rs"]
mod worker;
use std::collections::VecDeque;
fn main() {
    let mut s=worker::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(!s.extend(0,&[3]).unwrap());
    assert!(!s.open(0,0).unwrap());
    assert!(s.open(0,1).unwrap());
    assert!(!s.open(0,2).unwrap());
    let mut queue=VecDeque::new();
    let mut seed=1951591u64;
    for i in 0..1024 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let ids=[seed,0,u64::MAX];
        assert!(s.extend(0,&ids).unwrap());
        queue.extend(ids);
        while let Some(id)=queue.pop_front(){
            assert_eq!(s.front(0).unwrap(),id);
            assert_eq!(s.post(0,id^1,0).unwrap(),-1);
            let status=((seed>>32)%3) as u32;
            let action=s.post(0,id,status).unwrap();
            match status {
                1=>{queue.push_front(id);assert_eq!(action,0);break}
                2=>{queue.clear();assert_eq!(action,2);break}
                _=>assert_eq!(action,if queue.is_empty(){2}else{1}),
            }
        }
        assert_eq!(s.count(0).unwrap() as usize,queue.len());
        assert_eq!(s.check(0,7,i,2).unwrap(),1);
        assert!(!s.publish(0,7,i,2,0).unwrap());
        assert!(s.publish(0,7,i,2,i+1).unwrap());
        for (a,b,c) in [(6,i,2),(7,i+1,2),(7,i,3)] {assert_eq!(s.check(0,a,b,c).unwrap(),2);}
        assert_eq!(s.check(0,7,i,2).unwrap(),0);
        assert!(!s.settle(0,false).unwrap());
        assert!(s.settle(0,true).unwrap());
        assert!(!s.settle(0,true).unwrap());
        assert!(s.charge(0,2,1).unwrap());
    }
    let mut words=[0;5];
    assert!(!s.charge(0,5,1).unwrap());
    assert!(!s.charge(0,u32::MAX,1).unwrap());
    assert!(!s.work(0,&mut words[..4]).unwrap());
    assert!(s.work(0,&mut words).unwrap());
    assert_eq!(words,[0,0,1024,0,0]);
    s.destroy(0).unwrap();
    assert!(s.count(0).is_err());
    s.create(0).unwrap();
    assert!(!s.extend(0,&[3]).unwrap());
    assert_eq!(s.count(0).unwrap(),0);
    s.destroy(0).unwrap();
}
