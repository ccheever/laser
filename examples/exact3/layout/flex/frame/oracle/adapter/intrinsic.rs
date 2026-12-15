let mut steps=0;
loop{
    let q=f_run(8,&f_d(&[steps,limit,budget.remaining]));
    if q[1]!=0{budget.charge(1);}
    if q[0]==0{return FrameStep::Continue;}
    steps+=1;
    let result=frame.step(ctx,#[cfg(debug_assertions)] budget);
    if !matches!(result,FrameStep::Continue){return result;}
}
