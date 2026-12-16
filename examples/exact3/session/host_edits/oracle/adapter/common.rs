use ses_bindings as k;

pub(super) fn message(kind: u32, a: &str, b: &str, detail: Option<&str>, start: usize, end: usize) -> String {
    let size = a.len() as u64 + b.len() as u64 + detail.unwrap_or_default().len() as u64 + 256;
    if parts::wide(size as usize) {
        return parts::message(kind,a,b,detail,start as u64,end as u64);
    }
    let mut bytes = vec![0;size as usize];
    let n = k::ses_host_refusal(kind,a.as_bytes(),b.as_bytes(),
        detail.unwrap_or_default().as_bytes(),start as u64,end as u64,detail.is_some(),&mut bytes).unwrap();
    assert!(n>=0 && n as usize<=bytes.len());
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}

// One synchronous call owns the only host and offer slots. No request
// escapes this driver. Every new invocation gets a fresh local namespace.
pub(super) use k::SesHostEditOffer as Offer;

pub(super) trait OfferEvents {
    fn new(mode: u32) -> Self;
    fn op(&self) -> u32;
    fn finish(&mut self, status: u32, count: u64) -> u32;
    fn answer(&mut self, taken: &Answer) -> u32;
}

impl OfferEvents for Offer {
    fn new(mode: u32) -> Self {
        k::ses_host_offer(1,1,1,1,1,mode).unwrap()
    }

    fn op(&self) -> u32 { self.request.op }

    fn finish(&mut self, status: u32, count: u64) -> u32 {
        let q = &self.request;
        let done = k::SesCompletion { session:q.session,epoch:q.epoch,serial:q.serial,
            resource:q.resource,payload:q.payload,status,count };
        k::ses_host_complete(self,&done).unwrap()
    }

    fn answer(&mut self, taken: &Answer) -> u32 {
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

fn read_tag(result: &Result<Answered, Box<Diagnostic>>, inspect: bool) -> u32 {
    let tag=match result {
        Err(_) => 0,
        Ok(Answered::SelectionRead(_)) => 1,
        Ok(Answered::SelectionStale(_)) => 2,
        Ok(Answered::Inspected {..}) => 3,
        Ok(_) => 4,
    };
    k::ses_host_read(inspect,tag).unwrap()
}
