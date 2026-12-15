fn analyze_k(plan:&Plan,html:&[u8])->Option<([u8;32],[u32;3])>{
    let (mut hash,mut row)=([0;32],[0;3]);
    let mut tmp=vec![0;html.len()+17];
    match transaction_k::web_transaction_analyze(html,!plan.resources.is_empty(),&mut hash,&mut row,&mut tmp).unwrap(){
        0|-2=>None,1=>Some((hash,row)),code=>panic!("analyze {code}")
    }
}
fn payload_k(plan:&Plan,html:&[u8],row:&[u32],kept:&str,external:bool,param:bool)->Option<(Vec<u8>,String,Vec<u8>)>{
    let raw=&html[row[0] as usize..row[1] as usize];
    let (mut path,mut sri)=(vec![0;54],vec![0;51]);
    let value=crate::tx_patch::write_tx(raw.len(),|dst| transaction_k::web_transaction_build_wrap_payload(
        raw,kept.as_bytes(),row[2]!=0,external,plan.router.is_some(),param,dst,&mut path,&mut sri)).unwrap();
    if value.is_empty(){return None}
    if !external {path.clear();sri.clear();}
    Some((value.into_bytes(),String::from_utf8(path).unwrap(),sri))
}
fn wrap_k(html:&[u8],row:&[u32],data:&[u8],path:&str,sri:&[u8],param:bool)->String{
    crate::tx_patch::write_tx(html.len(),|dst|transaction_k::web_transaction_wrap_document(
        html,data,path.as_bytes(),sri,row[0],row[1],param,dst)).unwrap()
}
