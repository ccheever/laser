fn i_gate(op:u32,d:&IWord)->[u32;4]{
    let mut q=[0;4];
    flex_k::fx_i_gate(op,d,&mut q).unwrap();q
}
fn i_run(d:&[u32])->[u32;20]{
    let mut q=[0;20];flex_k::fx_i_line(d,&mut q).unwrap();q
}
fn i_used(m:&ContainerMetrics,a:usize,sum:i64)->Option<U>{
    let q=i_run(&i_pass(11,m,None,None,a as u32,sum));
    (q[0]!=0).then_some(u(q[1]))
}
fn i_add(d:&[u32])->[u32;8]{
    let mut q=[0;8];flex_k::fx_i_accumulate(d,&mut q).unwrap();q
}
