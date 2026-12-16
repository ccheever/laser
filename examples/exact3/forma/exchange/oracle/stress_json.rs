fn main(){
    let mut seed=7241u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    let mut tape=vec![0;1024];
    let mut err=vec![0;1024];
    let mut dst=vec![0;65536];
    let mut count=0;
    for i in 0..1_000_000{
        let s=document(i,&mut next);
        let bounded=i%2==0;
        let n=k::forma_import_json(s.as_bytes(),bounded,&mut tape,&mut err,&mut dst).unwrap() as usize;
        let want=json_answer(&s,bounded);
        assert!(n<=dst.len(),"{i} {s:?} {n}");
        if dst[..n]!=want{
            panic!("case {i} {s:?}\nK {:?}\nRust {:?}\n{:?}\n{:?}",String::from_utf8_lossy(&dst[..n]),String::from_utf8_lossy(&want),&dst[..n],want)
        }
        count+=1
    }
    println!("{count}")
}
