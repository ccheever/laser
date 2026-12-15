let data=i_place(it,m,line,idx,main_cursor,auto_idx,s,inner,tree.style(it.node),calc);
let mut p=[0;16];
flex_k::fx_i_place(&data,&mut p).unwrap();
if p[0]==0{return None;}
let (w,h)=(u(p[1]),u(p[2]));
let flow_offset=LayoutPoint{x:u(p[3]),y:u(p[4])};
let offset=LayoutPoint{x:u(p[5]),y:u(p[6])};
main_cursor=i_read(&p[7..]);auto_idx=p[9] as usize;
let (child_id,child_overflow,child_bl,child_proof)=if p[0]==2{
    (guard.take(idx).unwrap(),it.prebuilt_overflow,it.prebuilt_baselines,it.prebuilt_proof)
}else{
    let stretch=(p[11]!=i32::MIN as u32).then_some(u(p[11]));
    let child_space=child_layout_space(space.env,item_basis,c_inner,c_definite,a,b,it,u(p[10]),stretch);
    let baseline=(p[12]!=0).then_some(u(p[13]));
    let bls=Baselines{first:baseline,last:baseline};
    let cproof=read_proof(p[14]);
    let cov=LayoutRect{width:w,height:h,..Default::default()};
