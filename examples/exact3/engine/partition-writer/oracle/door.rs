#[cfg(test)]
impl<D:StoreDirectory> PagedWriter<'_,D>{
    pub fn answer(&mut self,op:CollectionOp)->CollectionReply{
        use exact_collection_api::{Cut,Invalid};
        let valid=match &op{
            CollectionOp::Open{app_id,name}=>(app_id.as_str(),name.as_str())==self.names,
            CollectionOp::Read{from,..}=>*from==Cut::Low,_=>true,
        };
        let open=self.opened;
        let tag=op.kind() as u64;
        let answer=self.original_answer(op);
        if !self.unchecked_open{
            let code=match &answer{
                CollectionReply::Opened(Err(OriginRefusal::Descriptor))=>4,
                CollectionReply::Opened(_)=>0,
                CollectionReply::Read(Err(OriginRefusal::NotOpen))=>5,
                CollectionReply::Read(Err(OriginRefusal::InvalidWindow(Invalid::Span)))=>6,
                CollectionReply::Read(_)=>1,
                CollectionReply::Paged(p) if matches!(**p,Err(PageRefused::Replace(ReplaceRefusal::NotOpened)))=>7,
                CollectionReply::Paged(_)=>2,CollectionReply::Replaced(_)=>8,CollectionReply::Edited(_)=>9,
            };
            crate::record("door",&[open as u64,tag,valid as u64,code,
                matches!(answer,CollectionReply::Opened(Ok(_))) as u64,self.opened as u64]);
        }
        answer
    }
}
#[test]
fn authority(){
    for (i,e) in [Refusal::Busy,Refusal::HostFailure,Refusal::LostAuthority,Refusal::LostReply,Refusal::Full,
        Refusal::DamagedStore,Refusal::IncompatibleStore,Refusal::SchemaChanged,Refusal::Exhausted].into_iter().enumerate(){
        use exact_collection_api::origin::StoreWhy;
        let code=match crate::served::port(e.clone()){
            OriginRefusal::Store(StoreWhy::ReopenStore)=>2,
            OriginRefusal::RecoveryRequired=>3,
            OriginRefusal::Store(StoreWhy::RetryWhenAvailable)=>1,
            OriginRefusal::Store(StoreWhy::FreeSpaceAndRetry)=>5,
            OriginRefusal::Descriptor=>7,OriginRefusal::Damaged=>9,_=>unreachable!()
        };
        crate::record("failure",&[i as u64+1,crate::served::passing(&e) as u64,
            lost_authority(&PageRefusal::Store(e)) as u64,code]);
    }
}
