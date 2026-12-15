use exact_game_scenario::{sweep_forks,sweep_forks_parallel,FeelTarget,SweepOutcome};
use exact_game_core::{Sim,ForkBudget,World};
fn observe_sweep(candidates:&[f32],ranked:&[SweepOutcome<f32>],target:FeelTarget,threads:usize){
    let mut ranking=vec![u8::try_from(candidates.len()).expect("length exceeds field width"),u8::try_from(threads).unwrap()];
    let mut taken=vec![false;candidates.len()];
    for item in ranked {
        let index=candidates.iter().enumerate().position(|(i,&x)|!taken[i] && x==item.param).unwrap();
        taken[index]=true;
        ranking.push(u8::try_from(index).unwrap());
        ranking.extend(item.error.to_le_bytes());
        let t=&item.trace;
        let mut row=Vec::new();
        row.extend(target.apex_value.to_le_bytes());
        row.extend(target.ticks_to_apex.to_le_bytes());
        row.extend(target.apex_tolerance.to_le_bytes());
        row.extend(target.ticks_tolerance.to_le_bytes());
        row.extend(t.apex_value.to_le_bytes());
        row.extend(t.ticks_to_apex.to_le_bytes());
        row.extend(t.final_value.to_le_bytes());
        row.extend(item.error.to_le_bytes());
        row.push(item.satisfied as u8);
        for (_,value) in &t.samples {row.extend(value.to_le_bytes());}
        record_vector("trace",&row);
    }
    record_vector("rank",&ranking);
}
