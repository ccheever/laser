pub fn runtime_kept(p:&Plan)->bool{crate::k::kh_runtime_kept(&crate::pack::plan(p,&[])).unwrap()}
pub fn offers_tools(p:&Plan)->bool{
    let data=crate::pack::plan(p,&[]);
    let (mut j,mut d)=crate::scratch(&data);
    crate::k::kh_offers_tools(&data,&mut j,&mut d).unwrap()==1
}
