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
        let mut row=vec![ticks as u8,limit as u8,schedule.len() as u8];
        for entry in schedule {
            row.push(entry.tick.0 as u8);
            row.push(matches!(&entry.event.kind, InputKind::Pressed(a) if a=="boom") as u8);
        }
        row.extend((probes.len() as u32).to_le_bytes());
        for (step,hits,hit,hash) in probes {
            row.extend([step as u8,hits as u8,hit as u8]);
            if hit {row.extend(hash.to_le_bytes());}
        }
        if let Some(ref r)=result {
            row.extend([4,r.evaluations as u8,r.budget_exhausted as u8,r.shrunk_ticks as u8,r.shrunk_inputs as u8]);
            row.extend(r.failing_hash.to_le_bytes());
            for event in &r.reduced_schedule {row.push(schedule.iter().position(|e|e==event).unwrap() as u8);}
        } else {row.push(0);}
        record_vector("shrink",&row);
        if ticks==horizon && limit==max {return Ok(result)}
    }
    unreachable!()
}
