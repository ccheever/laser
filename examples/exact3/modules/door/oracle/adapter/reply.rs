use crate::*;
impl ModuleDoor {
    pub fn register_response_predicates(
        &mut self,
        package_id: impl Into<String>,
        predicates: Vec<ResponsePredicate>,
    ) {
        let k = &self.leases.0;
        let pkg = k.name(&package_id.into());
        for pred in predicates {
            let (lt, lv) = k.term(pred.lhs);
            let (rt, rv) = k.term(pred.rhs);
            k.call(
                112,
                &[
                    pkg,
                    k.name(&pred.operation),
                    k.name(&pred.name),
                    pred.op as u64 + 8 * (!pred.admission) as u64,
                    lt,
                    lv,
                    rt,
                    rv,
                ],
            );
        }
    }
    fn update_calls(&mut self, req: u64) -> Vec<(u64, LeaseId)> {
        let k = &self.leases.0;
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
        self.leases.0.transaction(reg, 105, &[req]);
        self.sync_events(None, None);
        self.update_calls(req)
    }
    pub fn retire_stale_call(&mut self, reg: &mut HostCoordinatorRegistry, req: u64) -> bool {
        if self.leases.0.transaction(reg, 106, &[req]) == 0 {
            return false;
        }
        self.sync_events(None, None);
        self.update_calls(req);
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
        self.resolve(reg, req, reply.is_ok(), reply.as_ref().ok())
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
        let k = &self.leases.0;
        let key = k.name("result");
        let v = value.map_or(0, |v| k.value(0, key, v));
        let status = k.transaction(reg, 113, &[request_id, mutated as u64, v, key]);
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
                let reason=format!("{PROTOCOL_VIOLATION}: response predicate `{predicate}` failed for `{package_id}.{operation}`");
                message = Some(reason.clone());
                Err(DoorError::ProtocolViolation {
                    code: PROTOCOL_VIOLATION.into(),
                    package_id,
                    operation,
                    predicate,
                    reason,
                })
            }
            _ => Err(k.invalid(status - 100)),
        };
        self.sync_events(message, None);
        (result, self.update_calls(request_id))
    }
}
