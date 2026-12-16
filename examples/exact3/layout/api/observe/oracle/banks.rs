// A tiny loan forces the same spill path as a full u32-sized buffer.
#[test]
fn segmented_vectors() {
    let j=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    assert_eq!(j.unfinished(),None);
    let mut jobs=Bookmarks::default();
    let key=|index|NodeKey{index,generation:1};
    for i in 0..9 {jobs.keep_in(j.arena(),key(i),FragmentId(i),13,2);}
    jobs.remove(j.arena(),&key(2));
    jobs.keep_in(j.arena(),key(8),FragmentId(11),17,2);
    jobs.keep_in(j.arena(),key(12),FragmentId(12),19,2);
    assert_eq!(jobs.0.len(),5);
    assert_eq!(jobs.get(&key(8)).unwrap().serial,17);
    assert!(jobs.get(&key(2)).is_none());
    let bank=jobs.bank(&key(8)).unwrap();
    let (_,token)=bank.change(4,super::obs_wire::key(key(8)),0,0);
    let loan=&mut bank.loans[token];
    for i in [32u64,u64::MAX,1,31,16,0,32,1,14] {loan.insert(i,2);}
    assert_eq!(loan.pages.len(),4);
    assert_eq!(loan.iter().copied().collect::<Vec<_>>(),[0,1,14,16,31,32,usize::MAX]);
    let mut c=[0;9];
    assert!(k::la_obs_begin(&mut c,1<<32,1,0,1,0,0,15,31,64,64).unwrap());
    let mut seen=Vec::new();
    while loan.poll(&mut c)==2 {seen.push(c[5]-1);}
    assert_eq!(seen,[0,1,14,31,32]);
    jobs.clear(j.arena());
    assert_eq!(j.arena().release_queue().drain(200),9+7+1);
}
