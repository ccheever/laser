#[path="../src/work/selection_tests.rs"]
mod reference;
#[path="selection_adapter.rs"]
mod adapted;
macro_rules! snapshot {
    ($counts:expr) => {{
        let x=$counts;
        [x.closures,x.dependency_edges,x.path_checks,x.steps,x.cargo_input_probes,x.projection_builds]
    }}
}
macro_rules! update {
    ($work:ident,$tag:expr,$n:expr) => {{
        match $tag {
            0=>$work.closures($n),1=>$work.dependency_edges($n),
            2=>$work.path_checks($n),3=>$work.steps($n),
            4=>$work.cargo_input_probes($n),_=>$work.projection_builds($n)
        }
    }}
}
pub fn run(n:usize) {
    let mut short=[0;23];
    assert_eq!(crate::inventory::lo_inventory_selection(0,0,1,&mut short,&[0;6]),Err(crate::inventory::LaserError::ContractViolation));
    assert_eq!(short,[0;23]);
    let a=reference::SelectionWork::default();
    let b=adapted::SelectionWork::default();
    let mut random=0xf76543a98u64;
    let mut updates=[0usize;6];
    for i in 0..n {
        random=random.wrapping_mul(6364136223846793005).wrapping_add(1);
        for slot in 0..6 {
            let v=match (i+slot)%11 {0=>0,1=>u64::MAX,2=>1,3=>1<<63,_=>random};
            update!(a,slot,v);
            update!(b,slot,v);
            updates[slot]+=1;
        }
        assert_eq!(snapshot!(a.counts()),snapshot!(b.counts()),"iteration {i} seed {random:x}");
    }
    std::thread::scope(|scope|{
        for id in 0..3 {
            let (a,b)=(&a,&b);
            scope.spawn(move|| for _ in 0..10000 {a.steps(id+1);b.steps(id+1);});
        }
    });
    assert_eq!(snapshot!(a.counts()),snapshot!(b.counts()));
    println!("selection={updates:?}");
}
