for size in [0,1,4096,65516,65517,65518,65536] {
    let mut s=Session::new(1,0);
    let mut held=Held::default();
    let mut q=VecDeque::from([HostRecord::new(0,"packet",&vec![0;size])]);
    write(&mut s,&mut q,&mut held);
    let rows:Vec<HostRecord>=data::decode(&s.output).unwrap();
    println!("limit {size} {} {} {}",held.1,rows[0].kind,s.output.len());
    if size<2 || rows[0].kind==4 {println!("wire {size} {}",crate::hex(&s.output));}
}
for n in [8,64] {
    let mut held=Held::default();
    let mut s=Session::new(1,0);
    for i in 0..63+n {
        let mut q=VecDeque::from([HostRecord::new(0,&format!("row{i}"),&data::encode(&"x".repeat(4096)))]);
        write(&mut s,&mut q,&mut held);
        println!("aggregate {i} {} {} {}",held.1,held.2.len(),s.output[4]);
    }
}
