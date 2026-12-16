use exact_game_scenario::{ScheduledInput,ShrinkReport};
use exact_game_core::{Checkpoint,Sim,Tick,InputEvent,ForkBudget};
fn shrink_schedule(base:&Checkpoint,schedule:&[ScheduledInput],horizon:u64,max:usize,budget:ForkBudget,
                   mut pred:impl FnMut(&Sim)->bool)->Result<Option<ShrinkReport>,String>{
    for (limit,ticks) in [(0,horizon),(1,horizon),(2,horizon),(3,horizon),(5,horizon),(9,horizon),(64,0),(64,10),(max,horizon)]{
        let mut probes=Vec::new();
        let result=exact_game_scenario::shrink_schedule(base,schedule,ticks,limit,budget,|sim|{
            let hits=sim.world().query::<&Counter>().iter().next().unwrap().1.hits;
            let hit=pred(sim);
            probes.push((sim.tick().0,hits,hit,if hit {sim.hash()} else {0}));
            hit
        })?;
        let mut row=vec![u8::try_from(ticks).unwrap(),u8::try_from(limit).unwrap(),u8::try_from(schedule.len()).expect("length exceeds field width")];
        for entry in schedule {
            row.push(u8::try_from(entry.tick.0).unwrap());
            row.push(matches!(&entry.event.kind, InputKind::Pressed(a) if a=="boom") as u8);
        }
        row.extend((u32::try_from(probes.len()).expect("length exceeds field width")).to_le_bytes());
        for (step,hits,hit,hash) in probes {
            row.extend([u8::try_from(step).unwrap(),u8::try_from(hits).unwrap(),hit as u8]);
            if hit {row.extend(hash.to_le_bytes());}
        }
        if let Some(ref r)=result {
            row.extend([4,u8::try_from(r.evaluations).unwrap(),r.budget_exhausted as u8,u8::try_from(r.shrunk_ticks).unwrap(),u8::try_from(r.shrunk_inputs).unwrap()]);
            row.extend(r.failing_hash.to_le_bytes());
            for event in &r.reduced_schedule {row.push(u8::try_from(schedule.iter().position(|e|e==event).unwrap()).unwrap());}
        } else {row.push(0);}
        record_vector("shrink",&row);
        if ticks==horizon && limit==max {return Ok(result)}
    }
    unreachable!()
}

// At the first failing step k the best schedule is half-open. The fork
// runs for at most eight ticks and the single evaluation prevents ddmin
// from removing an erroneously retained event later.
#[test]
fn shrink_horizon_cut() {
    let mut sim=Sim::new::<ShrinkGame>((),1,Identity::default()).unwrap();
    let checkpoint=sim.checkpoint();
    for k in 1..=4 {
        for t in 0..=5 {
            let event=press(t,"boom");
            let report=shrink_schedule(&checkpoint,std::slice::from_ref(&event),8,1,
                ForkBudget{ticks:40,bytes:1024*1024},|child|child.tick().0==k)
                .unwrap().unwrap();
            assert_eq!(report.shrunk_ticks,k);
            assert_eq!(report.shrunk_inputs,usize::from(t<k));
            assert_eq!(report.reduced_schedule,if t<k {vec![event]} else {vec![]});
        }
    }
}
