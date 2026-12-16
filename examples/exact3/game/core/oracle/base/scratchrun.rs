include!("scratchrun_game.rs");

fn exercise(mut sim: Sim, delayed: bool, arg: bool, budgets: &[u64]) {
    eprintln!("{}\n{}\n{}",u8::from(delayed),u8::from(arg),budgets.len());
    for &budget in budgets {
        eprintln!("{budget}");
        let mut keys=[0;2];
        let mut failed=0;
        let mut tick=0;
        let mut count=0;
        if let Err(fault)=sim.prove_scratch(budget) {
            failed=1;
            tick=fault.tick.0;
            count=fault.types.len();
            for (i,name) in fault.types.iter().enumerate() {
                keys[i]=if *name==std::any::type_name::<Buffer>() {1}
                    else {assert_eq!(*name,std::any::type_name::<Leaking>()); 2};
            }
        }
        let total=sim.world().resource::<Total>().0;
        println!("{failed}\n{tick}\n{count}\n{}\n{}\n{}\n{total}\n{}",keys[0],keys[1],sim.tick().0,sim.hash());
    }
}

fn main() {
    for arg in [false,true] {
        for budgets in [&[0,1,1,0,3,7,2,1][..],&[8,2,2,3]] {
            let sim=Sim::new::<Example>(arg,7,Identity::default()).unwrap();
            exercise(sim,false,arg,budgets);
            let sim=Sim::new::<Delay>(arg,1,Identity::default()).unwrap();
            exercise(sim,true,arg,budgets);
        }
    }
}
