pub(crate) struct TxBodies {
    pub derives:Vec<u32>, pub inputs:Vec<u32>, pub ends:Vec<u32>,
}
impl TxBodies {
    pub fn new(plan:&Plan)->Self{
        let derives=plan.derives.iter().flat_map(|d|[d.body.offset,d.body.len]).collect();
        let mut inputs=Vec::new();
        let ends=plan.resources.iter().map(|r|{
            inputs.extend(crate::active::resource_inputs(plan,r).flat_map(|c|[c.offset,c.len]));
            u32::try_from(inputs.len()/2).unwrap()
        }).collect();
        Self{derives,inputs,ends}
    }
}
pub(crate) fn tx_ops(plan:&Plan,code:exact_plan::Code)->Vec<u64>{
    let view=TxBodies::new(plan);
    let mut dst=vec![0;2*code.len as usize+32];
    loop {
        let n=transaction_k::web_transaction_active(&plan.code,code.offset,code.len,
            &view.derives,&view.inputs,&view.ends,&mut dst).unwrap();
        if n == -1 {dst.resize(dst.len().checked_mul(2).unwrap(),0); continue}
        dst.truncate(2*usize::try_from(n).unwrap());
        return dst
    }
}
pub(crate) fn tx_body(plan:&Plan,code:exact_plan::Code)->Option<Vec<u64>>{
    let mut out=vec![0;2*code.len as usize];
    let n=transaction_k::web_transaction_body_ops(plan.code(code),&mut out).unwrap();
    out.truncate(usize::try_from(n).ok()?);
    Some(out)
}
fn tx_request(plan:&Plan,f:&exact_plan::FetchesRow)->Result<String,String>{
    if crate::resource::sources::carried(plan,f){return crate::resource::sources::request(plan,f)}
    let mut names=String::new();
    let ends:Vec<u32>=plan.fetch_parts(f.params).map(|(name,_)|{
        names.push_str(name);names.len().try_into().unwrap()
    }).collect();
    let url=plan.str(f.url);
    let method=plan.str(f.method);
    let mut tmp=vec![0;names.len().max(url.len()).max(method.len())*6+2];
    Ok(crate::tx_patch::write_tx(tmp.len(),|dst|transaction_k::web_mutation_request(method.as_bytes(),
        url.as_bytes(),names.as_bytes(),&ends,(!plan.str(f.body).is_empty()) as u8,&mut tmp,dst)).unwrap())
}
fn tx_gate(gates:&[String],initial:&str)->String{
    let get=|i:usize|gates.get(i).map(String::as_bytes).unwrap_or_default();
    crate::tx_patch::write_tx(initial.len(),|dst|transaction_k::web_mutation_gate(0,gates.len() as u32,
        get(0),get(1),initial.as_bytes(),dst)).unwrap()
}
