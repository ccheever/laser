let mut q=[0;28];
flex_k::fx_i_metrics(&d,&mut q).unwrap();
if q[0]==0{return None;}
let pair=|j:usize|[u(q[j]),u(q[j+1])];
let opt=|j:usize|core::array::from_fn(|i|(q[j+2]&(1<<i)!=0).then_some(u(q[j+i])));
Some(ContainerMetrics{a:q[1] as usize,b:q[27] as usize,c_pad:core::array::from_fn(|i|u(q[2+i])),c_border:s.border,
    c_edges:pair(6),c_min:pair(8),c_max:opt(10),c_inner:opt(13),c_definite:[q[16]&1!=0,q[16]&2!=0],
    fit_offer:(q[18]!=0).then_some(u(q[17])),col_max_content:q[19]!=0,c_gap:pair(20),item_basis:opt(22),
    sole_flex:if q[25]!=0{sole_flex}else{None},abs_count:q[26] as usize})
