let data=i_include(s,calc,m,size,&bounds,it,child_overflow,offset,w,h,flow_offset.y,child_bl,
    li,num_lines,baselines,first_aligned,last_aligned,proved,child_proof);
let mut q=[0;16];
flex_k::fx_i_include(&data,&mut q).unwrap();
bounds.fx_update(core::array::from_fn(|i|i_read(&q[2*i..])),q[15]);
baselines=Baselines{first:(q[8]!=0).then_some(u(q[9])),last:(q[10]!=0).then_some(u(q[11]))};
first_aligned=q[12]!=0;last_aligned=q[13]!=0;proved=q[14]!=0;
