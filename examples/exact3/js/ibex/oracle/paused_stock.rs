struct Owner<'a>(&'a IbexAppCarrier);
impl<'a> Owner<'a> {
    fn new(vm: &'a IbexAppCarrier) -> Self {
        Self(vm)
    }
    fn start(&mut self, _ticket: u64, args: &[u8]) -> Box<LocalCall> {
        Box::new(self.0.start_local_call("run", args))
    }
    fn dispatch(&self, job: &mut LocalCall) -> LocalRequest {
        assert!(job.take_reply().is_none());
        let [req]: [LocalRequest; 1] = job.take_requests().try_into().unwrap();
        req
    }
    fn complete(
        &self,
        job: &mut LocalCall,
        _ticket: u64,
        id: u64,
        result: Option<Result<Vec<u8>, String>>,
    ) -> bool {
        result.is_some_and(|r| job.complete(id, r).is_ok())
    }
    fn reply(&self, job: &mut LocalCall) -> Option<Reply> {
        job.take_reply()
    }
}
