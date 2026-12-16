// Worker-local test client. Only the Rust VM holds and traces the promise.
// K supplies all call handles, dispatch fields and resume commands.
use crate::k;
struct Owner<'a> {
    vm: &'a IbexAppCarrier,
    carrier: k::IbexAppCarrier,
    roots: std::collections::BTreeMap<u64, Box<LocalCall>>,
}
struct Paused {
    job: k::LocalCall,
    rows: Vec<k::LocalRequest>,
    // Equivalent of the triple outside the VM in ApplePausedJob.
    loan: (u64, u64, u64),
}

impl<'a> Owner<'a> {
    fn new(vm: &'a IbexAppCarrier) -> Self {
        Self {
            vm,
            carrier: k::ibx_shared_carrier(5, 7).unwrap(),
            roots: Default::default(),
        }
    }
    fn start(&mut self, ticket: u64, args: &[u8]) -> Paused {
        let mut job = k::LocalCall::default();
        let capability = match ticket {
            0 => 19,
            44 => 23,
            81 => 27,
            _ => unreachable!(),
        };
        assert!(k::ibx_shared_start(&mut self.carrier, &mut job, ticket, capability).unwrap());
        let call = job.call;
        assert!(
            self.roots
                .insert(call, Box::new(self.vm.start_local_call("run", args)))
                .is_none()
        );
        Paused {
            job,
            rows: Vec::new(),
            loan: (ticket, capability, call),
        }
    }
    fn dispatch(&mut self, paused: &mut Paused) -> LocalRequest {
        let job = &mut paused.job;
        let vm = self.roots.get_mut(&job.call).unwrap();
        assert!(vm.take_reply().is_none());
        let batch = vm.take_requests();
        let mut text = vec![None];
        let mut args = vec![None];
        paused
            .rows
            .resize(job.live as usize + batch.len(), Default::default());
        for req in batch {
            text.push(Some(req.package));
            text.push(Some(req.operation));
            args.push(Some(req.args));
            let operation = (text.len() - 1) as u64;
            assert!(
                k::ibx_shared_request(
                    job,
                    &mut paused.rows,
                    req.id,
                    operation - 1,
                    operation,
                    (args.len() - 1) as u64
                )
                .unwrap()
            );
        }
        let mut send = k::LocalRequest::default();
        let mut sent = Vec::new();
        while k::ibx_shared_dispatch(job, &mut paused.rows, &mut send).unwrap() {
            assert_eq!(send.call, paused.loan.2);
            let row = k::ibx_shared_find(job, &paused.rows, send.id).unwrap();
            assert!(row < job.live, "K sent an unknown inner ID");
            sent.push(LocalRequest {
                id: send.id,
                package: text[send.package as usize].take().unwrap(),
                operation: text[send.operation as usize].take().unwrap(),
                args: args[send.args as usize].take().unwrap(),
            });
        }
        assert!(k::ibx_shared_park(job).unwrap());
        let [req]: [LocalRequest; 1] = sent.try_into().unwrap();
        req
    }
    fn release(&mut self, paused: &mut Paused) {
        let handle = k::ibx_shared_release(&mut paused.job, &mut paused.rows).unwrap();
        assert_eq!(handle, paused.loan.2);
        drop(self.roots.remove(&handle).unwrap());
    }
    fn complete(
        &mut self,
        paused: &mut Paused,
        ticket: u64,
        id: u64,
        result: Option<Result<Vec<u8>, String>>,
    ) -> bool {
        let (outer, capability, handle) = paused.loan;
        let (kind, body) = match result {
            None => (0, None),
            Some(Ok(bytes)) => (2, Some(bytes)),
            Some(Err(message)) => (3, Some(message.into_bytes())),
        };
        let mut loans = [None, body];
        let mut run = k::IbxLocalResume::default();
        // A parked row cannot be resumed, even with the correct completion.
        assert!(
            !k::ibx_shared_resume(
                &mut paused.job,
                &mut paused.rows,
                5,
                ticket,
                handle,
                id,
                kind,
                1,
                &mut run
            )
            .unwrap()
        );
        assert!(
            k::ibx_shared_detach(&self.carrier, &mut paused.job, outer, capability, handle)
                .unwrap()
        );
        if !k::ibx_shared_resume(
            &mut paused.job,
            &mut paused.rows,
            5,
            ticket,
            handle,
            id,
            kind,
            u64::from(kind != 0),
            &mut run,
        )
        .unwrap()
        {
            self.release(paused);
            return false;
        }
        let bytes = loans[run.payload as usize].take().unwrap();
        let result = match run.kind {
            2 => Ok(bytes),
            3 => Err(String::from_utf8(bytes).unwrap()),
            _ => panic!("invalid K result kind"),
        };
        self.roots
            .get_mut(&run.call)
            .expect("K selected a missing paused call")
            .complete(run.id, result)
            .unwrap();
        true
    }
    fn reply(&mut self, paused: &mut Paused) -> Option<Reply> {
        let reply = self.roots.get_mut(&paused.job.call).unwrap().take_reply();
        if reply.is_some() {
            self.release(paused);
        }
        reply
    }
}
impl Drop for Owner<'_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert!(self.roots.is_empty());
        }
    }
}
