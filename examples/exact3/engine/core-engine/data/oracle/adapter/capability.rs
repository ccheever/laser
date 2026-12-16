#[derive(Clone)]
pub struct Capability {
    record: WorkCapability,
    words: [u64;4],
    stamp: reply_authority::ReplyStamp,
}
impl core::fmt::Debug for Capability {
    fn fmt(&self, f:&mut core::fmt::Formatter<'_>)->core::fmt::Result {
        f.debug_struct("Capability")
            .field("record",&self.record)
            .field("info",&self.info())
            .field("stamp",&self.stamp)
            .finish()
    }
}
impl Capability {
    pub fn ticket(&self)->Ticket {
        let mut ticket=[0];
        assert_eq!(ce_bindings::ce_capability_ticket(&self.words,&mut ticket).unwrap(),0);
        ticket[0]
    }
    pub fn info(&self)->CapabilityInfo {
        let [ticket,session,generation,owner]=self.words;
        CapabilityInfo{ticket,session,generation,owner,kind:exact_engine_api::Kind::OneShot}
    }
}
