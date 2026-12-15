// Pull samples out of the pinned fixture. No instruction arithmetic is
// repeated here. All derived fields are the answers of the original Run.
fn split(v:u64)->[u32;2]{[v as u32,(v>>32) as u32]}
fn audit_run(run:&Run,witness:&str,asked:u64,index:usize){
    let mut row=[0;64];
    let a=Awaited{run:0,wanders:None,witness:witness.into(),asked};
    let kind=["block","end","reply","drop","balance"].iter().position(|v|*v==witness).unwrap();
    let site=match run.at.site{
        Site::Reply=>1,Site::Drop=>2,Site::Frame("balance",_)=>3,_=>0
    };
    row[..8].copy_from_slice(&[40,run.passes as u32,kind as u32,asked as u32,
        (asked>>32) as u32,site,run.after.try_into().unwrap(),index as u32]);
    let mut d=[0;16];
    let (crossings,resolved)=calibration::crossings(&run.raw(),BOUND);
    for i in 0..run.passes{
        let r=run.readings[i];
        let start=10+6*i;
        for (j,v) in [r.instructions,r.system,r.asked].into_iter().enumerate(){
            row[start+2*j..start+2*j+2].copy_from_slice(&split(v))
        }
        d[0]|=(run.disturbed(i) as u32)<<i;
        d[9]|=(run.past(i,BOUND as f64) as u32)<<i;
        d[10]|=(witnessed(&a,run,i) as u32)<<i;
    }
    for crossing in &crossings{
        d[2]|=1<<crossing.reading;
        if crossing.reading==index{d[13..15].copy_from_slice(&split(crossing.allowance))}
    }
    d[1]=run.quiet() as u32;
    d[3]=resolved as u32;
    d[4]=run.unread() as u32;
    d[5..7].copy_from_slice(&split(run.least()));
    d[7..9].copy_from_slice(&split(run.most()));
    d[11..13].copy_from_slice(&split(run.own_instructions(index)));
    d[15]=crossings.len() as u32;
    publish(&row,&d);
}
fn audit_fixture(run:&Run){
    for w in ["block","end","reply","drop","balance"]{
        for index in 0..run.passes {audit_run(run,w,1<<20,index)}
    }
}
#[test]
fn cost_edges(){
    let mut state=99487_u64;
    let mut next=||{state=state.wrapping_mul(6364136223846793005).wrapping_add(1);state};
    for j in 0..4096{
        let n=1+j%PASSES;
        let site=[Site::New,Site::Reply,Site::Drop,Site::Frame("balance","layout")][j%4];
        let mut run=Run{at:At{site,node:None,pass:1,step:1},readings:[Sample::default();PASSES],
            passes:n,own:u64::MAX,cold:false,after:j%3};
        let base=next()>>2;
        let asked=next();
        for i in 0..n{
            let instructions=[0,1,909,BOUND-1,BOUND,BOUND+1,10_025_000,25_000_000,
                (1<<32)+1,next()%2_000_000,next(),u64::MAX][(j+i)%12];
            let delta=if i==0{0}else{[0,1,399,400,401,402,1000,1001,1101,1<<32,u64::MAX/909,next()%700][(j*7+i)%12]};
            let amount=[asked.saturating_sub(1),asked,asked.saturating_add(1)][(j+i)%3];
            run.readings[i]=Sample{instructions,system:base+delta,asked:amount};
            run.own=run.own.min(base+delta);
        }
        let w=["block","end","reply","drop","balance"][j%5];
        audit_run(&run,w,asked,(next()%n as u64) as usize);
    }
}
