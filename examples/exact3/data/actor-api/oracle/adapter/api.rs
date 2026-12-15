#[allow(unused_imports)]
mod k {
    include!(env!("K_BINDINGS"));
}
// Rust exposes &'static str. Keep storage for each K string. The K
// computation and length check run even on repeat failures.
fn transition(code: u32) -> &'static str {
    static TEXT: [std::sync::OnceLock<String>; 37] = [const { std::sync::OnceLock::new() }; 37];
    let mut bytes = [0; 128];
    let n = k::actor_transition(&mut bytes, code).unwrap() as usize;
    assert!(n > 0 && n <= bytes.len());
    let text = std::str::from_utf8(&bytes[..n]).unwrap();
    let stored = TEXT[code as usize].get_or_init(|| text.into());
    assert_eq!(stored, text);
    stored
}
impl From<BudgetError> for ActorError {
    fn from(e: BudgetError) -> Self {
        let mut words = [0; 3];
        assert_eq!(
            k::actor_budget_error(&mut words, e.field.as_bytes(), e.value as _, e.limit as _)
                .unwrap(),
            0
        );
        Self::BudgetExceeded {
            field: &e.field[..words[0] as usize],
            value: words[1] as _,
            limit: words[2] as _,
        }
    }
}
type Q = [u64; 22];

// Each table and the string lengths within it share the K slice limit.
pub(crate) fn table_length(n: usize) -> Result<u32, ActorError> {
    u32::try_from(n).map_err(|_| ActorError::BudgetExceeded {
        field: "actor_predicate_bytes", value: n, limit: u32::MAX as usize,
    })
}

impl ActorDoor {
    pub fn new(
        account_partition_id: impl Into<String>,
        account_partition_epoch: u64,
        carrier_generation: u64,
        budget: DecodeBudget,
    ) -> Self {
        let mut door = Self {
            account_partition_id: account_partition_id.into(),
            account_partition_epoch,
            carrier_generation,
            budget,
            retired: false,
            max_ordering_cursors: 0,
            region: std::sync::Mutex::new(vec![0; 64]),
        };
        let mut q = door.query(0, 0);
        assert_eq!(door.call(&mut q, &[], &[]), 0);
        door.max_ordering_cursors = q[7] as _;
        door
    }
    fn query(&self, op: u64, id: u64) -> Q {
        let mut q = [0; 22];
        q[..8].copy_from_slice(&[
            op,
            id,
            self.account_partition_epoch,
            self.carrier_generation,
            self.retired as _,
            self.budget.max_text as _,
            self.budget.max_bytes as _,
            self.max_ordering_cursors as _,
        ]);
        q
    }
    fn call(&self, q: &mut Q, key: &[u8], payload: &[u8]) -> u32 {
        let mut m = self.region.lock().unwrap();
        loop {
            let code = k::actor_door(
                &mut m,
                q,
                self.account_partition_id.as_bytes(),
                key,
                payload,
            )
            .unwrap();
            if code != 99 {
                return code;
            }
            let size = (m.len() * 2).min(u32::MAX as usize);
            assert!(size > m.len(), "actor region exceeds K slice limit");
            m.resize(size, 0)
        }
    }
    fn error(&self, code: u32, q: &Q, key: &str) -> ActorError {
        use ActorError::*;
        match code {
            11 => VersionDisagreement {
                expected: WIRE_VERSION_V2,
                got: q[11] as _,
            },
            12 => RetiredCarrier {
                carrier_generation: q[3],
            },
            13 => UnknownGrant { grant_id: q[16] },
            14 => DuplicateStream { stream_id: q[1] },
            15 => WrongPartition {
                expected: self.account_partition_id.clone(),
                got: key.into(),
            },
            16 => StaleCarrierGeneration {
                expected: q[3],
                got: q[11],
            },
            17 => StaleAccountEpoch {
                expected: q[2],
                got: q[10],
            },
            18 => WrongShape {
                expected: q[16] as _,
                got: q[12] as _,
            },
            19 => SequenceGap {
                expected: q[16],
                got: q[13],
            },
            20 => CreditExhausted {
                requested_bytes: q[16] as _,
                remaining_items: q[17] as _,
                remaining_bytes: q[18] as _,
            },
            23 => BudgetExceeded {
                field: "max_text",
                value: key.len(),
                limit: q[5] as _,
            },
            24 => BudgetExceeded {
                field: "max_bytes",
                value: q[14] as _,
                limit: q[6] as _,
            },
            25 => BudgetExceeded {
                field: "max_ordering_cursors",
                value: q[16] as _,
                limit: q[7] as _,
            },
            30..=36 => InvalidTransition(transition(code)),
            _ => panic!("K status {code}"),
        }
    }
    fn unit(&self, mut q: Q, key: &str) -> Result<(), ActorError> {
        match self.call(&mut q, key.as_bytes(), &[]) {
            0 => Ok(()),
            code => Err(self.error(code, &q, key)),
        }
    }
    fn grant(
        &self,
        op: u64,
        id: u64,
        g: PassthroughGrant,
        items: usize,
        bytes: usize,
    ) -> Result<(), ActorError> {
        let mut q = self.query(op, id);
        q[8..15].copy_from_slice(&[
            g.grant_id,
            g.correlation,
            g.account_partition_epoch,
            g.carrier_generation,
            g.permitted_shape_id as _,
            items as _,
            bytes as _,
        ]);
        q[19] = g.stream_id;
        self.unit(q, &g.account_partition_id)
    }
    pub fn register_stream(
        &mut self,
        g: PassthroughGrant,
        items: usize,
        bytes: usize,
    ) -> Result<(), ActorError> {
        self.grant(1, g.stream_id, g, items, bytes)
    }
    pub fn reissue_grant(
        &mut self,
        id: u64,
        g: PassthroughGrant,
        items: usize,
        bytes: usize,
    ) -> Result<(), ActorError> {
        self.grant(4, id, g, items, bytes)
    }
    pub fn grant_credit(&mut self, id: u64, items: usize, bytes: usize) -> Result<(), ActorError> {
        let mut q = self.query(2, id);
        q[13] = items as _;
        q[14] = bytes as _;
        self.unit(q, "")
    }
    pub fn set_owner_life(&mut self, id: u64, life: OwnerLife) -> Result<(), ActorError> {
        let mut q = self.query(3, id);
        q[13] = life as _;
        self.unit(q, "")
    }
    pub fn sign_out(&mut self) -> u64 {
        let mut q = self.query(7, 0);
        assert_eq!(self.call(&mut q, &[], &[]), 0);
        self.account_partition_epoch = q[2];
        q[2]
    }
    pub fn retire_carrier(&mut self) -> Vec<u64> {
        let mut q = self.query(8, 0);
        assert_eq!(self.call(&mut q, &[], &[]), 0);
        self.retired = q[4] != 0;
        let m = self.region.lock().unwrap();
        let mut i = q[16] as usize;
        (0..q[17])
            .map(|_| {
                let h = m[i + 1];
                i = m[i] as _;
                h
            })
            .collect()
    }
    pub fn finish_open_handle(&mut self, id: u64) -> bool {
        self.call(&mut self.query(9, id), &[], &[]) == 0
    }
    pub fn open_handle_count(&self) -> usize {
        let mut q = self.query(10, 0);
        assert_eq!(self.call(&mut q, &[], &[]), 0);
        q[16] as _
    }
    fn stats(&self, id: u64) -> Option<Q> {
        let mut q = self.query(11, id);
        (self.call(&mut q, &[], &[]) == 0).then_some(q)
    }
    pub fn committed_count(&self, id: u64) -> Option<usize> {
        self.stats(id).map(|q| q[16] as _)
    }
    pub fn queued_count(&self, id: u64) -> Option<usize> {
        self.stats(id).map(|q| q[17] as _)
    }
    pub fn last_seq(&self, id: u64) -> Option<u64> {
        self.stats(id).map(|q| q[18])
    }
    pub fn remaining_credits(&self, id: u64) -> Option<(usize, usize)> {
        self.stats(id).map(|q| (q[19] as _, q[20] as _))
    }
    pub fn admit_delta(
        &mut self,
        d: StreamDelta,
        validate: impl FnOnce(&[u8], &DecodeBudget) -> Result<(), ActorError>,
        deliver: impl FnOnce(&StreamDelta) -> Result<(), ActorError>,
    ) -> Result<DeliveryVerdict, ActorError> {
        let mut q = self.query(6, d.stream_id);
        q[8..15].copy_from_slice(&[
            d.grant_id,
            d.correlation,
            d.account_partition_epoch,
            d.version as _,
            d.shape_id as _,
            d.seq,
            d.payload.len() as _,
        ]);
        let mut validate = Some(validate);
        let mut deliver = Some(deliver);
        loop {
            match self.call(&mut q, d.ordering_key.as_bytes(), &d.payload) {
                40 => {
                    validate.take().unwrap()(&d.payload, &self.budget)?;
                    q[15] = 1
                }
                41 => {
                    deliver.take().unwrap()(&d)?;
                    q[15] = 2
                }
                1 => {
                    return Ok(DeliveryVerdict::Accepted {
                        lookups: q[16] as _,
                    })
                }
                2 => return Ok(DeliveryVerdict::DuplicateDropped),
                3 => return Ok(DeliveryVerdict::HeldPaused),
                4 => return Ok(DeliveryVerdict::DroppedOwnerEnded),
                code => return Err(self.error(code, &q, &d.ordering_key)),
            }
        }
    }
    pub fn resume_stream(
        &mut self,
        id: u64,
        life: OwnerLife,
        mut deliver: impl FnMut(&StreamDelta) -> Result<(), ActorError>,
    ) -> Result<ResumeOutcome, ActorError> {
        let mut q = self.query(5, id);
        q[13] = life as _;
        let mut delivered = Vec::new();
        let mut error = None;
        loop {
            match self.call(&mut q, &[], &[]) {
                0 => {
                    return Ok(ResumeOutcome {
                        delivered,
                        remaining: q[16] as _,
                        error,
                    })
                }
                42 => {
                    let bytes = |p: u64, n: u64| {
                        self.region.lock().unwrap()[p as usize..(p + n) as usize]
                            .iter()
                            .map(|&x| x as u8)
                            .collect()
                    };
                    let d = StreamDelta {
                        version: WIRE_VERSION_V2,
                        correlation: q[9],
                        grant_id: q[8],
                        stream_id: id,
                        seq: q[17],
                        ordering_key: String::from_utf8(bytes(q[18], q[19])).unwrap(),
                        shape_id: q[12] as _,
                        account_partition_epoch: q[10],
                        payload: bytes(q[20], q[21]),
                    };
                    match deliver(&d) {
                        Ok(()) => {
                            q[15] = 1;
                            delivered.push(d)
                        }
                        Err(e) => {
                            q[15] = 2;
                            error = Some(e)
                        }
                    }
                }
                code => return Err(self.error(code, &q, "")),
            }
        }
    }
    pub fn check_reply_admission(
        &self,
        predicates: &[ActorResponsePredicate],
        request: &BTreeMap<String, String>,
        reply: &BTreeMap<String, String>,
    ) -> Result<(), ActorError> {
        fn string(v: &mut Vec<u8>, s: &str) -> Result<(), ActorError> {
            let n = table_length(s.len())?;
            table_length(v.len() + 4 + s.len())?;
            v.extend(n.to_le_bytes());
            v.extend(s.as_bytes());
            Ok(())
        }
        fn table(m: &BTreeMap<String, String>) -> Result<Vec<u8>, ActorError> {
            let mut v = vec![];
            for (k, s) in m {
                string(&mut v, k)?;
                string(&mut v, s)?;
            }
            Ok(v)
        }
        let mut fields = vec![];
        for p in predicates {
            fields.push(p.admission as _);
            string(&mut fields, &p.request_field)?;
            string(&mut fields, &p.reply_field)?;
        }
        let i = k::actor_predicate(&fields, &table(request)?, &table(reply)?).unwrap();
        if i == 0 {
            return Ok(());
        }
        let p = &predicates[i as usize - 1];

        let lhs = format!("{:?}", request.get(&p.request_field));
        let rhs = format!("{:?}", reply.get(&p.reply_field));
        let capacity = 128 + p.name.len() + p.request_field.len()
            + p.reply_field.len() + lhs.len() + rhs.len();
        table_length(capacity)?;
        let mut reason = vec![0; capacity];
        let size = k::actor_reason(
            &mut reason,
            p.name.as_bytes(),
            p.request_field.as_bytes(),
            lhs.as_bytes(),
            p.reply_field.as_bytes(),
            rhs.as_bytes(),
        )
        .unwrap();
        assert_ne!(size, u32::MAX);
        reason.truncate(size as _);
        Err(ActorError::ProtocolViolation {
            code: "protocol.violation",
            predicate: p.name.clone(),
            reason: String::from_utf8(reason).unwrap(),
        })
    }
}
