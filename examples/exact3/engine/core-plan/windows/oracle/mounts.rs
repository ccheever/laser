pub fn harvest() {
    exercise();
    let mut m=Mounts {retired:SEED.to_vec(),live:BTreeMap::new()};
    let mut seed=42u32;
    for i in 0..36 {
        let slot=SlotId{slot:i,generation:0};
        if i>2 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            m.retired.push(if i==3 {0} else {seed});
        }
        let before=m.retired.last().copied().unwrap_or(0);
        m.take(slot);
        println!("next {before} {}",m.live[&slot]);
    }
}
fn exercise(){
    let slot=|i| SlotId{slot:i,generation:if i==7 {1} else {0}};
    let mut map=BTreeMap::new();
    map.insert(slot(1),Children(vec![slot(2),slot(3),slot(4)]));
    map.insert(slot(2),Children(vec![slot(5),slot(6)]));
    let turn=Turn(&map);
    let mut walk=Walk::default();
    let mut m=Mounts{retired:vec![3,4,5,6,7,8,9,10],live:BTreeMap::new()};
    m.keep_or_take(slot(7));
    m.keep_or_take(slot(7));
    m.keep_or_take(slot(5));
    let roots=[(1,0),(0,1),(0,7),(1,7)].map(|(tag,i)|Mounted{slot:Some(slot(i)),child:if tag==0 {Child::Row(0)} else {Child::Space(0,1.)}});
    m.exchange(&roots,&[slot(4),slot(9),slot(3)],&mut walk,&turn);
    for i in [8,9,10] {m.keep_or_take(slot(i));}
    for i in 0..=10 {
        println!("live {} {}",u64::from(slot(i).slot)|(u64::from(slot(i).generation)<<32),m.live.get(&slot(i)).copied().unwrap_or(0));
    }
    for id in walk.subtree(&turn,slot(1)){println!("walk {}",id.slot);}
}
