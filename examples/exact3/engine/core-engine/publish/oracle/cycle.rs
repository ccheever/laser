fn NAME(t:&[Tables])->u64 {
    let mut p=MODULE::Publisher::new(1,1).unwrap().fold_behind();
    let mut last=None;
    let mut sum=0;
    for next in t {
        let r=p.make(last,next).unwrap().unwrap();
        let h=r.header;
        sum+=h.base+h.revision+r.nodes.len() as u64;
        p.acknowledge(&Acknowledgement::new(h.session,h.revision,h.generation)).unwrap();
        last=Some(next);
    }
    assert_eq!(&p.snapshot().tables(),last.unwrap());
    sum
}
