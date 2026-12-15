pub fn trace() {
    let mut sim=new(3);
    for n in 0..100 {
        let changed=entity(n%3);
        sim.edit(|w| w.require_mut::<Member>(changed).0+=1);
        for pass in 0..2 {
            let r=sim.present(&Settings::default());
            let mut shown=sim.looks().instances::<Shown>().map(|(_,v)|v.0).collect::<Vec<_>>();
            shown.sort();
            let input=sim.world().require::<Member>(changed).0;
            println!("turns {} {input} {pass} {} {} {} {}",
                changed.index,r.scopes_rerun,shown[0],shown[1],shown[2]);
        }
    }
}
