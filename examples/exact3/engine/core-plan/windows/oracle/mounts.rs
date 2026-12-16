pub fn harvest() {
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
