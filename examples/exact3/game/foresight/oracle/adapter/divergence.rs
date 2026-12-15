let mut a=base.open();
let mut b=base.open();
perturb_b(&mut b);
let key=|e:Entity|((e.index as u64)<<32)|e.generation as u64;
let mut keys=Vec::<u64>::new();
let mut ticks=Vec::<u64>::new();
let mut count=0u32;
for _ in 0..horizon_ticks {
    a.step(1);
    b.step(1);
    let tick=a.tick();
    if !port_ffi::fs_diverges(false,a.hash(),b.hash()).unwrap(){continue}
    let left=observe_entities(&a.world());
    let right=observe_entities(&b.world());
    let other:Vec<_>=right.iter().map(|(e,_)|key(*e)).collect();
    let mut used=vec![0u8;other.len()];
    let mut order=vec![0u32;other.len()];
    assert!(port_ffi::fs_index(&other,&mut order,&mut used).unwrap());
    let room=(count as usize).checked_add(left.len()).and_then(|n|n.checked_add(right.len()))
        .filter(|&n|n<u32::MAX as usize).expect("observation count exceeds K range");
    keys.resize(room,0);
    ticks.resize(room,0);
    for (e,val) in left {
        let i=port_ffi::fs_probe(key(e),&keys[..count as usize],&other,&order,&mut used).unwrap();
        if i==0x1_0000_0000 {continue}
        if i==0xffff_ffff || !(right[i as usize].1==val) {
            count=port_ffi::fs_remember(key(e),tick.0,&mut keys,&mut ticks,count).unwrap();
        }
    }
    count=port_ffi::fs_remaining(&other,&used,tick.0,&mut keys,&mut ticks,count).unwrap();
    assert_ne!(count,u32::MAX);
}
keys.into_iter().zip(ticks).take(count as usize).map(|(k,t)|EntityDivergence{
    entity:Entity{index:(k>>32) as u32,generation:k as u32},first_tick:Tick(t)
}).collect()
