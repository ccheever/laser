use crate::*;

pub(crate) struct Wire<'a>(pub(crate) &'a [u8]);
impl Loan for Wire<'_> {
    fn lend(&self, dst: &mut Vec<u8>) {
        dst.extend_from_slice(self.0)
    }
}

impl ModuleDoor {
    pub fn register_response_predicates(
        &mut self,
        package_id: impl Into<String>,
        predicates: Vec<ResponsePredicate>,
    ) {
        let k = &self.session;
        let pkg = k.name(&package_id.into());
        for pred in predicates {
            k.call(
                112,
                &[
                    pkg,
                    k.name(&pred.operation),
                    k.name(&pred.name),
                    pred.admission as u64,
                    k.save(&pred.ms_bytes()),
                ],
            );
        }
    }
    fn update_calls(&mut self, req: u64) -> Vec<(u64, LeaseId)> {
        let k = &self.session;
        if k.first(92, req) == 0 {
            self.calls.remove(&req);
        }
        k.wakes()
            .into_iter()
            .map(|(_, request, id)| {
                if let Some(call) = self.calls.get_mut(&request) {
                    call.lease = Some(id);
                }
                (request, id)
            })
            .collect()
    }
    pub fn cancel_call(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        req: u64,
    ) -> Vec<(u64, LeaseId)> {
        self.lease_transaction(reg, 105, &[req]);
        let wakes = self.update_calls(req);
        self.sync_events(None, None);
        wakes
    }
    pub fn retire_stale_call(&mut self, reg: &mut HostCoordinatorRegistry, req: u64) -> bool {
        self.import_fields();
        if self.lease_transaction(reg, 106, &[req]) == 0 {
            assert_eq!(self.session.call(130, &[]), 1);
            return false;
        }
        self.update_calls(req);
        self.sync_events(None, None);
        true
    }
    pub fn deliver_reply(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        req: u64,
        reply: &Result<Json, String>,
    ) -> Result<Vec<(u64, LeaseId)>, DoorError> {
        let (res, w) = self.deliver_reply_waking(reg, req, reply);
        res.map(|_| w)
    }
    pub fn deliver_reply_waking(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        req: u64,
        reply: &Result<Json, String>,
    ) -> (Result<(), DoorError>, Vec<(u64, LeaseId)>) {
        self.resolve(reg, req, false, reply.as_ref().ok())
    }
    pub fn complete_call(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        req: u64,
        mutated: bool,
    ) -> Result<Vec<(u64, LeaseId)>, DoorError> {
        let (res, w) = self.resolve(reg, req, mutated, None);
        res.map(|_| w)
    }
    fn resolve(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        request_id: u64,
        mutated: bool,
        value: Option<&Json>,
    ) -> (Result<(), DoorError>, Vec<(u64, LeaseId)>) {
        let k = &self.session;
        self.import_fields();
        let key = k.name("result");
        let v = value.map_or(0, |v| k.write_value(0, key, v, true));
        let mut cursor = 0;
        let mut ok = 0;
        let status = loop {
            let code =
                self.lease_transaction(reg, 113, &[request_id, mutated as u64, v, key, cursor, ok]);
            if code != 5 {
                break code;
            }
            cursor = k.answer(0);
            let pred = k.load(k.answer(1));
            let args = &self.calls[&request_id].args;
            let input = (Wire(&pred), args, value.unwrap()).ms_bytes();
            let mut answer = [0];
            assert_eq!(
                dependency::ms_evaluate_response_predicate(&input, &mut answer).unwrap(),
                1
            );
            ok = (answer[0] == b'1') as u64;
        };
        let mut message = None;
        let result = match status {
            0 => Ok(()),
            1 => Err(DoorError::DuplicateResolution { request_id }),
            2 => Err(DoorError::Cancelled { request_id }),
            3 => Err(DoorError::LeasePending { request_id }),
            4 => {
                let predicate = k.text(k.answer(0));
                let p = &self.calls[&request_id];
                let package_id = p.package_id.clone();
                let operation = p.operation.clone();
                let reason = crate::reason(23, 0, 0, &package_id, &operation, &predicate);
                message = Some(reason.clone());
                Err(DoorError::ProtocolViolation {
                    code: crate::reason(22, 0, 0, "", "", ""),
                    package_id,
                    operation,
                    predicate,
                    reason,
                })
            }
            _ => Err(k.invalid(status - 100)),
        };
        let wakes = self.update_calls(request_id);
        self.sync_events(message, None);
        (result, wakes)
    }
}
