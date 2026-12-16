use ses_bindings as k;

pub(super) fn message(kind: u32, a: &str, b: &str, detail: Option<&str>, start: usize, end: usize) -> String {
    let mut bytes = vec![0; a.len()+b.len()+detail.unwrap_or_default().len()+256];
    let n = k::ses_host_refusal(kind,a.as_bytes(),b.as_bytes(),
        detail.unwrap_or_default().as_bytes(),start as u64,end as u64,detail.is_some(),&mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}

// One synchronous call owns the only host and offer slots. No request
// escapes this driver. Every new invocation gets a fresh local namespace.
pub(super) struct Offer {
    request: k::SesRequest,
    mode: u32,
}

impl Offer {
    pub(super) fn new(mode: u32) -> Self {
        let request = k::ses_host_offer(1,1,1,1,1,mode).unwrap();
        Self { request, mode }
    }

    pub(super) fn op(&self) -> u32 { self.request.op }

    pub(super) fn finish(&mut self, status: u32, count: u64) -> u32 {
        let q = &self.request;
        let done = k::SesCompletion { session:q.session,epoch:q.epoch,serial:q.serial,
            resource:q.resource,payload:q.payload,status,count };
        k::ses_host_complete(&mut self.request,self.mode,&done).unwrap()
    }

    pub(super) fn answer(&mut self, taken: &Answer) -> u32 {
        let tag = match &taken.result {
            Err(_) => 0,
            Ok(Answered::StyleSet(_)) => 1,
            Ok(Answered::TokenSet(exact_session_host::Applied::Reopen)) => 3,
            Ok(Answered::TokenSet(_)) => 2,
            Ok(_) => 4,
        };
        self.finish(0,tag)
    }
}
