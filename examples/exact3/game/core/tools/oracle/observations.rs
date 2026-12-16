fn why(sim:&Sim,ticks:&str,kinds:&str,mail:&str,confirmed:u64) {
    let a=sim.why_awake();
    let groups=a.input.iter().map(|(t,n)|format!("{}={n}",t.0)).collect::<Vec<_>>().join(",");
    println!("awake\t{ticks}\t{kinds}\t{mail}\t{confirmed}\t{}\t{}\t{}\t{}\t{groups}\t{}\t{}\t{}\t{}",
        a.marked.len(),a.tracks.len(),a.arguments,a.is_empty(),
        a.messages.unconfirmed,a.messages.untaken,a.cues.unconfirmed,a.cues.untaken);
}
pub fn harvest() {
    let mut sim=still();
    why(&sim,"","","",0);
    sim.edit(|w|for i in 0..20 { w.require_mut::<Body>(sim_entity(i)).position.x+=1.0; });
    why(&sim,"","","",0);
    let mut sim=still();
    for at in [4,6,4] {sim.input(pressed(at,"other")).unwrap();}
    why(&sim,"4,4,6","000","",0);
    sim.advance(6,&settings());
    sim.set_args(Args{movers:0,..Args::default()});
    why(&sim,"7","1","",0);
    let mut sim=bell(&[]).unwrap();
    sim.hold_confirmation();
    sim.advance(1,&settings());
    ring(&mut sim,1,0).unwrap();
    sim.advance(1,&settings());
    why(&sim,"","","1",0);
    sim.confirm(Tick(1)).unwrap();
    why(&sim,"","","1",2);
    let mut sim=Sim::new::<Probe>(Probing::default(),5,Identity::default()).unwrap();
    for steps in [1,16,1] {
        sim.advance(steps,&settings());
        why(&sim,"","","",0);
    }
    for seed in 1..=10 {
        for skip in [false,true] {
            let mut a=Sim::new::<FirstMessage>((),1,Identity::default()).unwrap();
            if skip {a.inject(Fault::OrderSkipsEmitted);}
            let b=a.permuted(seed);
            let d=first_order_dependence(&a,&b,&Script{events:vec![],ticks:1});
            let mut clean=Sim::new::<FirstMessage>((),1,Identity::default()).unwrap();
            let mut alt=clean.permuted(seed);
            clean.step(1);
            alt.step(1);
            let section=match first_difference(&clean.save(),&alt.save()).unwrap().map(|d|d.section) {
                Some(Section::Messages)=>10,None=>0,other=>panic!("{other:?}"),
            };
            println!("order\t{seed}\t0\t1\t0\t{skip}\t{section}\t{}",d.map_or(u64::MAX,|d|d.tick.0));
        }
    }
    let mut a=meter(&[]);
    let b=a.permuted(7);
    let events=vec![pressed(2,"bump"),pressed(4,"drop"),pressed(5,"give"),pressed(7,"end")];
    let d=first_order_dependence(&a,&b,&Script{events,ticks:10});
    println!("order\t7\t0\t10\t4\tfalse\t0\t{}",d.map_or(u64::MAX,|d|d.tick.0));
    let mut a=started::<Drift>(Args::default());
    a.step(30);
    let b=a.permuted(7);
    let d=first_order_dependence(&a,&b,&Script{events:vec![],ticks:570}).unwrap();
    assert_eq!(d.difference.section,Section::Messages);
    println!("order\t7\t30\t570\t0\tfalse\t10\t{}",d.tick.0);
}
