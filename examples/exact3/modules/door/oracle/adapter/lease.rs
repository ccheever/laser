use crate::store::Store;

impl Store {
    pub fn resource(&self, key: &ResourceKey) -> u64 {
        self.call(
            6,
            &[self.name(&key.package_id), self.name(&key.resource_name)],
        )
    }
    fn key(&self, id: u64) -> ResourceKey {
        ResourceKey::new(self.text(self.get(id, 0)), self.text(self.get(id, 1)))
    }
    fn display_key(&self, id: u64) -> String {
        let key = self.key(id);
        crate::reason(36, 0, 0, &key.package_id, &key.resource_name, "")
    }
    // Exclusive loans cannot cross owner boundaries. Marshal policies
    // and holders between owners for the duration of one transaction.
    pub fn transfer(&self, dst: &Store) {
        dst.call(57, &[]);
        for i in self.rows(50) {
            dst.call(
                50,
                &[dst.resource(&self.key(self.get(i, 0))), self.get(i, 1)],
            );
        }
        for i in self.rows(51) {
            dst.call(
                53,
                &[dst.resource(&self.key(self.get(i, 0))), self.get(i, 1)],
            );
        }
    }
    pub fn transaction(&self, reg: &mut HostCoordinatorRegistry, op: u32, args: &[u64]) -> u64 {
        reg.0.transfer(self);
        let status = self.call(op, args);
        reg.0.call(134, &[]);
        self.transfer(&reg.0);
        status
    }
    pub fn admission(
        &self,
        status: u64,
        req: u64,
        name: &str,
        parent: Option<LeaseId>,
    ) -> Result<Admission, DoorError> {
        let id = self.answer(0);
        let parent = parent.map_or(0, |l| l.0);
        match status {
            1 => Ok(Admission::Acquired(LeaseId(id))),
            2 => Ok(Admission::Inherited(LeaseId(id))),
            3 => Ok(Admission::Queued(WaiterId(id))),
            4 => Err(DoorError::Cancelled { request_id: req }),
            5 => Err(DoorError::StaleLease { lease_id: parent }),
            6 => Err(DoorError::ReentrancyError {
                reason: crate::reason(34, parent, 0, &crate::store::debug_string(name), "", ""),
            }),
            7 => {
                let extra =
                    crate::store::joined(self.rows(61).map(|p| self.display_key(self.get(p, 1))));
                Err(DoorError::ReentrancyError {
                    reason: crate::reason(
                        35,
                        parent,
                        0,
                        &crate::store::debug_string(name),
                        &extra,
                        "",
                    ),
                })
            }
            8 => Err(DoorError::Busy {
                resource: self.display_key(id),
            }),
            9 => panic!("attempt to add with overflow"),
            _ => panic!("lease status {status}"),
        }
    }
    pub fn wakes(&self) -> Vec<WokenWaiter> {
        self.rows(59)
            .map(|i| {
                (
                    WaiterId(self.get(i, 0)),
                    self.get(i, 1),
                    LeaseId(self.get(i, 2)),
                )
            })
            .collect()
    }
}
#[derive(Clone, Debug, Default)]
pub struct HostCoordinatorRegistry(pub(crate) Store);
impl HostCoordinatorRegistry {
    pub fn register(&mut self, key: ResourceKey, policy: CoordinatorPolicy) {
        self.0.call(50, &[self.0.resource(&key), policy as u64 + 1]);
    }
    pub fn policy(&self, key: &ResourceKey) -> Option<CoordinatorPolicy> {
        match self.0.call(51, &[self.0.resource(key)]) {
            0 => None,
            1 => Some(CoordinatorPolicy::Share),
            2 => Some(CoordinatorPolicy::ExclusiveLease),
            3 => Some(CoordinatorPolicy::RefuseSecond),
            _ => unreachable!(),
        }
    }
    pub fn can_acquire(&self, key: &ResourceKey, s: u64) -> Result<bool, DoorError> {
        let id = self.0.resource(key);
        match self.0.call(52, &[id, s]) {
            2 => Err(DoorError::Busy {
                resource: self.0.display_key(id),
            }),
            n => Ok(n != 0),
        }
    }
    pub fn mark_acquired(&mut self, key: &ResourceKey, s: u64) {
        self.0.call(53, &[self.0.resource(key), s]);
    }
    pub fn mark_released(&mut self, key: &ResourceKey, s: u64) {
        self.0.call(54, &[self.0.resource(key), s]);
    }
    pub fn destroy_session(&mut self, s: u64) {
        self.0.call(55, &[s]);
    }
    pub fn active_holders(&self, key: &ResourceKey) -> usize {
        usize::try_from(self.0.call(56, &[self.0.resource(key)])).unwrap()
    }
}
#[derive(Clone, Debug, Default)]
pub struct LeaseManager(pub(crate) Store);
impl LeaseManager {
    pub fn admit(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        s: u64,
        req: u64,
        name: &str,
        keys: &BTreeSet<ResourceKey>,
        contention: ContentionPolicy,
        retain: bool,
        allowed: BTreeSet<String>,
        parent: Option<LeaseId>,
    ) -> Result<Admission, DoorError> {
        let k = &self.0;
        k.call(
            60,
            &[
                parent.is_some() as u64,
                s,
                req,
                k.name(name),
                retain as u64,
                0,
                contention as u64,
                parent.map_or(0, |l| l.0),
            ],
        );
        for key in keys {
            k.call(61, &[k.resource(key)]);
        }
        for n in allowed {
            k.call(62, &[k.name(&n)]);
        }
        let status = k.transaction(reg, 63, &[]);
        k.admission(status, req, name, parent)
    }
    pub fn release(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        id: LeaseId,
        mutated: bool,
    ) -> Vec<WokenWaiter> {
        self.0.transaction(reg, 64, &[id.0, mutated as u64]);
        self.0.wakes()
    }
    pub fn suspend_non_reentrant(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        id: LeaseId,
    ) -> Result<(SuspendedLeaseToken, Vec<WokenWaiter>), DoorError> {
        let k = &self.0;
        if k.transaction(reg, 65, &[id.0]) == 0 {
            return Err(DoorError::StaleLease { lease_id: id.0 });
        }
        let epochs: BTreeMap<_, _> = k
            .rows(62)
            .map(|p| (k.key(k.get(p, 0)), k.get(p, 1)))
            .collect();
        Ok((
            SuspendedLeaseToken {
                request_id: k.answer(2),
                resources: epochs.keys().cloned().collect(),
                epochs,
            },
            k.wakes(),
        ))
    }
    pub fn resume_non_reentrant(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        s: u64,
        name: &str,
        token: &SuspendedLeaseToken,
        contention: ContentionPolicy,
    ) -> Result<Admission, DoorError> {
        let k = &self.0;
        k.call(123, &[s, token.request_id, k.name(name), contention as u64]);
        for key in &token.resources {
            k.call(61, &[k.resource(key)]);
        }
        for (key, epoch) in &token.epochs {
            k.call(124, &[k.resource(key), *epoch]);
        }
        let status = k.transaction(reg, 125, &[]);
        k.admission(status, token.request_id, name, None)
    }
    pub fn cancel_without_lease(&mut self, req: u64) -> bool {
        self.0.call(66, &[req]) != 0
    }
    pub fn is_cancelled(&self, req: u64) -> bool {
        self.0.call(70, &[req]) != 0
    }
    pub fn is_active(&self, id: LeaseId) -> bool {
        self.0.call(69, &[id.0]) != 0
    }
    pub fn queued_len(&self) -> usize {
        self.0.count(55)
    }
    pub fn destroy_session(&mut self, reg: &mut HostCoordinatorRegistry, s: u64) {
        self.0.transaction(reg, 67, &[s]);
    }
}

// Transport the seven typed tables across an exclusive transaction.
// Names and key indices are local to the destination. K resolves parent
// references, discards retired edges and rebuilds resource links.
impl Store {
    pub(crate) fn lend_leases(&self, dst: &Store) {
        dst.call(116, &[]);
        for tag in 52..=58 {
            for p in self.rows(tag) {
                let mut row = [0; 10];
                for (i, value) in row[..9].iter_mut().enumerate() {
                    *value = self.get(p, i as u64);
                }
                match tag {
                    52 => row[0] = dst.resource(&self.key(row[0])),
                    54 | 55 => row[3] = dst.name(&self.text(row[3])),
                    56 | 57 => {
                        row[9] = self.get(row[0], 8);
                        row[0] = self.get(row[0], 0);
                        row[1] = if tag == 56 {
                            dst.resource(&self.key(row[1]))
                        } else {
                            dst.name(&self.text(row[1]))
                        };
                    }
                    _ => {}
                }
                dst.call(116, &row);
            }
        }
    }
}

impl crate::ModuleDoor {
    pub(crate) fn lease_transaction(
        &self,
        reg: &mut HostCoordinatorRegistry,
        op: u32,
        args: &[u64],
    ) -> u64 {
        self.leases.0.lend_leases(&self.session);
        let status = self.session.transaction(reg, op, args);
        self.leases.0.call(134, &[]);
        self.session.lend_leases(&self.leases.0);
        status
    }
}
