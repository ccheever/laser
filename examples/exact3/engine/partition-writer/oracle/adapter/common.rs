fn failure(why:&exact_collection_api::Refusal)->u32{
    use exact_collection_api::Refusal::*;
    match why{
        Busy=>1,HostFailure=>2,LostAuthority=>3,LostReply=>4,
        Full=>5,DamagedStore=>6,IncompatibleStore=>7,SchemaChanged=>8,_=>9,
    }
}
fn same(a:&str,b:&str)->bool{ffi::pw_same(a.as_bytes(),b.as_bytes()).unwrap()}
fn admit(op:&CollectionOp,paged:bool)->Result<SlotKind,Refused>{
    let limit=match op {CollectionOp::Read{limit,..}=>*limit,_=>0};
    match ffi::pw_admit(op.kind() as u32,limit as u64,paged).unwrap(){
        0=>Ok(SlotKind::Open),1=>Ok(SlotKind::Edit),2=>Ok(SlotKind::Read),
        6=>Err(Refused::ReadLimit(limit)),7=>Err(Refused::MigrationRequired),_=>unreachable!()
    }
}
