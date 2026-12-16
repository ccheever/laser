fn sweep_loan(s:&Sweep)->kg::P3SweepRow{
    let (key,ids,rest,approach,support)=*s;
    kg::P3SweepRow{
        low:u64::from(key.low.index)|(u64::from(key.low.generation)<<32),
        high:u64::from(key.high.index)|(u64::from(key.high.generation)<<32),
        low_part:key.low_subshape,high_part:key.high_subshape,
        a:ids[0].try_into().unwrap(),b:ids[1].try_into().unwrap(),
        restitution:rest,approach_x:approach.x,approach_y:approach.y,approach_z:approach.z,
        support:support as u32,
    }
}
fn solver_sweep_pairs(s:&SolverScratch,pairs:&mut Vec<u32>){
    let input:Vec<_>=s.ccd.sweeps.iter().map(sweep_loan).collect();
    let start=pairs.len();
    pairs.resize(start+2*input.len(),0);
    assert!(kg::p3_solver_sweep_pairs(&input,input.len().try_into().unwrap(),s.bodies.len().try_into().unwrap(),
        start.try_into().unwrap(),pairs).unwrap());
}
