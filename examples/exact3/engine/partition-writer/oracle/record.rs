#[cfg(test)]
fn record(group:&str, row:&[u64]) {
    use std::{fs::OpenOptions,io::Write};
    let path=std::path::PathBuf::from(std::env::var_os("PW_CAPTURE").unwrap()).join(group);
    let line=format!("{row:?}\n");
    OpenOptions::new().append(true).create(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
}
thread_local!{
    static CALLS:std::cell::RefCell<Vec<u64>>=const{std::cell::RefCell::new(Vec::new())};
}
fn seen(event:u64, error:u64, value:u64){
    CALLS.with_borrow_mut(|calls|calls.extend([event,error,value]));
}
fn fail_code(e:&exact_collection_api::Refusal)->u64{
    use exact_collection_api::Refusal::*;
    match e{Busy=>1,HostFailure=>2,LostAuthority=>3,LostReply=>4,Full=>5,DamagedStore=>6,
        IncompatibleStore=>7,SchemaChanged=>8,_=>9}
}
fn why_code(e:&OriginRefusal)->u64{
    match e{
        OriginRefusal::Store(StoreWhy::RetryWhenAvailable)=>1,
        OriginRefusal::Store(StoreWhy::ReopenStore)=>2,
        OriginRefusal::RecoveryRequired=>3,
        OriginRefusal::Store(StoreWhy::OpenAsCurrentWriter)=>11,
        OriginRefusal::Descriptor=>12,OriginRefusal::InvalidWindow(_)=>13,_=>9
    }
}
fn reply_code(reply:&CollectionReply)->u64{
    match reply{
        CollectionReply::Edited(EditDelivery::Reconcile{..})=>10,
        CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused{why,..}))|
        CollectionReply::Opened(Err(why))|CollectionReply::Read(Err(why))|
        CollectionReply::Replaced(Err(ReplaceRefusal::Port(why)))=>why_code(why),
        CollectionReply::Replaced(Err(ReplaceRefusal::Store(e)))=>100+fail_code(e),
        CollectionReply::Replaced(Err(ReplaceRefusal::NotOpened))=>14,
        CollectionReply::Replaced(Err(ReplaceRefusal::NotServed))=>15,
        CollectionReply::Replaced(Err(_))=>9,_=>0,
    }
}
fn collection_call<T>(event:u64,result:Result<T,exact_collection_api::Refusal>,value:impl FnOnce(&T)->u64)->Result<T,exact_collection_api::Refusal>{
    seen(event,result.as_ref().err().map_or(0,fail_code),result.as_ref().map_or(0,value));
    result
}
fn reopen_call(result:Result<(),Refused>)->Result<(),Refused>{
    let code=match &result{
        Ok(())=>0,Err(Refused::Store(Refusal::Superseded{..}))=>11,
        Err(Refused::Store(Refusal::Busy))=>1,Err(Refused::Store(Refusal::HostFailure(_)))=>2,
        Err(Refused::Origin(e))=>why_code(e),_=>9
    };
    seen(12,code,0);
    result
}
fn bool_call(event:u64,flag:bool)->bool{seen(event,flag as u64,0);flag}
fn edit_call(result:EditDelivery)->EditDelivery{
    seen(8,reply_code(&CollectionReply::Edited(result.clone())),0);result
}
fn origin_call<T>(event:u64,result:Result<T,OriginRefusal>)->Result<T,OriginRefusal>{
    seen(event,result.as_ref().err().map_or(0,why_code),0);result
}
