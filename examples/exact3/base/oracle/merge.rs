include!("ordering.rs");
fn main() {
    let mut g=Seed(0x4003_ee0c);
    for trial in 0..1004 {
        let n=if trial<1000 {trial%397} else {100_003};
        let mut keys:Vec<_>=(0..n).map(|_|if trial%3==0 {g.next()%15} else {g.next()}).collect();
        if trial==1000 { keys.sort_unstable(); }
        if trial==1001 { keys.sort_unstable_by(|a,b|b.cmp(a)); }
        if trial==1002 { keys.fill(u64::MAX); }
        for order in 0..4 {
            let mut p=vec![u32::MAX;n+1];
            let mut work=p.clone();
            let mut want:Vec<_>=(0..n as u32).collect();
            want.sort_by(|&a,&b|compare_key(keys[a as usize],keys[b as usize],order));
            assert!(base_merge(&keys,order,&mut p,&mut work).unwrap());
            assert_eq!(p[n],u32::MAX);
            assert_eq!(work[n],u32::MAX);
            assert_eq!(&p[..n],want);
            for x in [0,1<<63,u64::MAX,g.next(),keys.first().copied().unwrap_or_default()] {
                assert_eq!(base_binary_search(&keys,&p,x,order).unwrap(),find_key(&keys,&want,x,order));
            }
        }
    }
    println!("4016 stable merges, 20080 searches, four 100003-key shapes");
    let keys:Vec<_>=(0..65536).map(|_|g.next()%4096).collect();
    let mut p=vec![0;keys.len()];
    let mut work=p.clone();
    let mut q=p.clone();
    bench("merge65536",3,||{
        assert!(base_merge(bb(&keys),0,&mut p,&mut work).unwrap());
        bb(&p)[123]
    },||{
        q.iter_mut().enumerate().for_each(|(i,x)|*x=i as u32);
        q.sort_by(|&i,&j|keys[i as usize].cmp(&keys[j as usize]));
        bb(&q)[123]
    });
}
