use ses_bindings as k;

const FETCH: [FailureKind; 5] = [
    FailureKind::Network,
    FailureKind::Timeout,
    FailureKind::Refused,
    FailureKind::Status,
    FailureKind::Decode,
];
const CALL: [CallFailureKind; 3] = [
    CallFailureKind::UnknownSource,
    CallFailureKind::BadArguments,
    CallFailureKind::Unavailable,
];

impl Failure {
    fn tag(self) -> u32 {
        match self {
            Self::Fetch(f) => f as u32,
            Self::Call(c) => c as u32 + 5,
        }
    }

    pub fn reply(self, name: &str) -> Reply {
        failure_reply(self.tag(), name)
    }

    pub fn step(self, name: String) -> Step {
        let mut row = [0; 3];
        assert!(k::ses_failure_step(self.tag(), &mut row).unwrap());
        let span = Default::default();
        match row[0] {
            10 => Step::FailFetch {
                prefix: name,
                kind: match row[1] {
                    u32::MAX => None,
                    v => Some(
                        [
                            FetchWord::Timeout,
                            FetchWord::Refused,
                            FetchWord::Status,
                            FetchWord::Decode,
                        ][v as usize],
                    ),
                },
                times: Some(row[2]),
                span,
            },
            11 => Step::FailCall {
                source: name,
                kind: [
                    CallWord::UnknownSource,
                    CallWord::BadArguments,
                    CallWord::Unavailable,
                ][row[1] as usize],
                times: row[2],
                span,
            },
            _ => unreachable!(),
        }
    }
}

fn failure_reply(tag: u32, name: &str) -> Reply {
    let mut dst = vec![0; name.len() + 64];
    let len = k::ses_failure_reply(tag, name.as_bytes(), &mut dst).unwrap();
    dst.truncate(len.try_into().unwrap());
    let message = String::from_utf8(dst).unwrap();
    match tag {
        0..=4 => Reply::Failed {
            kind: FETCH[tag as usize],
            message,
        },
        _ => Reply::Called(Err(CallFailure {
            kind: CALL[tag as usize - 5],
            message,
        })),
    }
}

#[derive(Default)]
pub(crate) struct Table {
    rows: Vec<u32>,
    bytes: Vec<u8>,
    payloads: Vec<u32>,
    data: Vec<u8>,
    pub hits: Hits,
    carrier: k::SesAskCount,
    errors: Errors,
    #[cfg(test)]
    counts: tests::Counts,
}

impl Table {
    fn field(&self, slot: u32, field: u32) -> &[u8] {
        let span = k::ses_fault_view(&self.payloads, slot, field).unwrap();
        assert_ne!(span, u64::MAX);
        let start = (span >> 32) as usize;
        &self.data[start..start + span as u32 as usize]
    }

    fn response(&self, slot: u32) -> Reply {
        let meta = k::ses_fault_view(&self.payloads, slot, 0).unwrap();
        assert_ne!(meta, u64::MAX);
        let text = |i| String::from_utf8(self.field(slot, i).to_vec()).unwrap();
        Reply::Response {
            status: (meta >> 32).try_into().unwrap(),
            headers: (0..meta as u32)
                .map(|i| (text(3 + 2 * i), text(4 + 2 * i)))
                .collect(),
            body: self.field(slot, 2).to_vec(),
        }
    }

    pub fn arm(&mut self, step: &Step) -> bool {
        let (op, key, method, kind, times, response) = match step {
            Step::AnswerFetch {
                prefix,
                method,
                status,
                headers,
                body,
                ..
            } => (
                9,
                prefix,
                method.as_deref(),
                0,
                None,
                Some((*status, headers.as_slice(), body.as_bytes())),
            ),
            Step::FailFetch {
                prefix,
                kind,
                times,
                ..
            } => (
                10,
                prefix,
                None,
                kind.map_or(u32::MAX, |k| k as u32),
                *times,
                None,
            ),
            Step::FailCall {
                source,
                kind,
                times,
                ..
            } => (11, source, None, *kind as u32, Some(*times), None),
            Step::PassFetch { prefix, .. } => (12, prefix, None, 0, None, None),
            _ => (0, &String::new(), None, 0, None, None),
        };
        #[cfg(test)]
        let before = self.rows.get(8).copied().unwrap_or_default();
        let row = loop {
            let code = k::ses_fault_arm(
                &mut self.rows,
                &mut self.bytes,
                op,
                key.as_bytes(),
                method.is_some(),
                method.unwrap_or("").as_bytes(),
                kind,
                times.is_some(),
                times.unwrap_or_default(),
                step.span().line,
                0,
            )
            .unwrap();
            if code != -1 {
                break code;
            }
            assert!(grow(&mut self.rows) | grow(&mut self.bytes));
        };
        assert!(row >= 0);
        if row == 0 {
            return false;
        }
        if row != 1 {
            let mut tmp = Vec::new();
            let (status, headers, body) = response.unwrap_or((0, &[], &[]));
            let lengths: Vec<u32> = headers
                .iter()
                .flat_map(|(name, value)| {
                    [
                        u32::try_from(name.len()).unwrap(),
                        u32::try_from(value.len()).unwrap(),
                    ]
                })
                .collect();
            let slot = loop {
                match k::ses_checks_save(
                    &mut self.rows,
                    row.try_into().unwrap(),
                    &mut self.payloads,
                    &mut self.data,
                    key.as_bytes(),
                    status.into(),
                    body,
                    &lengths,
                    &mut tmp,
                )
                .unwrap()
                {
                    -3 => assert!(grow(&mut tmp)),
                    -1 => assert!(grow(&mut self.payloads) | grow(&mut self.data)),
                    n if n > 0 => break n.try_into().unwrap(),
                    _ => unreachable!(),
                }
            };
            for (name, value) in headers {
                assert!(k::ses_fault_header(
                    &mut self.payloads,
                    &mut self.data,
                    slot,
                    name.as_bytes(),
                    value.as_bytes()
                )
                .unwrap());
            }
            #[cfg(test)]
            for _ in 0..self.rows[8].wrapping_sub(before) {
                self.counts.arm();
            }
        }
        let mut tmp = Vec::new();
        loop {
            match k::ses_checks_retire(
                &mut self.rows,
                &mut self.payloads,
                &self.data,
                &mut tmp,
                &mut self.errors.directory,
                &mut self.errors.data,
            )
            .unwrap()
            {
                1 => return true,
                -3 => assert!(grow(&mut tmp)),
                -1 => assert!(grow(&mut self.errors.directory) | grow(&mut self.errors.data)),
                _ => unreachable!(),
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn probe(&mut self, name: &str, method: Option<&str>) -> u32 {
        k::ses_fault_lookup(
            &mut self.rows,
            &self.bytes,
            name.as_bytes(),
            method.is_some(),
            method.unwrap_or("").as_bytes(),
        )
        .unwrap()
    }

    pub fn deliver(
        &mut self,
        name: &str,
        method: Option<&str>,
        door: impl FnOnce(Reply) -> Result<Work<CapabilityInfo>, String>,
    ) -> bool {
        self.deliver_ticket(0, name, method, |_, reply| door(reply))
    }

    pub fn observe_carrier(&mut self, configured: bool) -> u64 {
        k::ses_checks_asks(&mut self.carrier, true, false, false, configured).unwrap()
    }

    pub fn carrier_asks(&self) -> usize {
        k::ses_checks_total(self.carrier)
            .unwrap()
            .try_into()
            .unwrap()
    }

    pub fn take_messages(&mut self) -> Vec<String> {
        let out = self.messages();
        assert!(
            k::ses_checks_take(&mut self.errors.directory, out.len().try_into().unwrap()).unwrap()
        );
        out
    }

    pub fn messages(&self) -> Vec<String> {
        self.errors.messages()
    }

    pub fn deliver_ticket(
        &mut self,
        ticket: u64,
        name: &str,
        method: Option<&str>,
        door: impl FnOnce(u64, Reply) -> Result<Work<CapabilityInfo>, String>,
    ) -> bool {
        let verb = method.unwrap_or("").as_bytes();
        #[cfg(test)]
        let before = self.rows.get(12).copied().unwrap_or_default();
        #[cfg(test)]
        if self.counts.seed {
            self.probe(name, method);
        }
        let mut pending = k::SesDoor::default();
        let mut send = [0; 2];
        let n = k::ses_checks_begin(
            &mut self.rows,
            &self.bytes,
            name.as_bytes(),
            method.is_some(),
            verb,
            ticket,
            &mut pending,
            &mut send,
        )
        .unwrap();
        #[cfg(test)]
        for _ in 0..self
            .rows
            .get(12)
            .copied()
            .unwrap_or_default()
            .wrapping_sub(before)
        {
            self.counts.lookup();
        }
        if n == 0 {
            return false;
        }
        let reply = match n - 1 {
            8 => self.response(send[1].try_into().unwrap()),
            kind => failure_reply(kind.try_into().unwrap(), name),
        };
        let answer = door(send[0], reply.clone());
        let why = answer.as_ref().err().map_or(&[][..], |s| s.as_bytes());
        let mut tmp = Vec::new();
        loop {
            match k::ses_checks_end(
                &mut self.rows,
                &mut pending,
                send[0],
                answer.is_ok(),
                why,
                &self.payloads,
                &self.data,
                &mut tmp,
                &mut self.errors.directory,
                &mut self.errors.data,
                &mut self.hits.directory,
            )
            .unwrap()
            {
                -4 => assert!(grow(&mut self.hits.directory)),
                -3 => assert!(grow(&mut tmp)),
                -1 => assert!(grow(&mut self.errors.directory) | grow(&mut self.errors.data)),
                0 => {
                    assert!(answer.is_err());
                    return true;
                }
                event if event > 0 => {
                    assert_eq!(event as usize, self.hits.objects.len() + 1);
                    self.hits.objects.push(Some(Hit {
                        work: answer.unwrap(),
                        reply,
                    }));
                    return true;
                }
                _ => unreachable!(),
            }
        }
    }

    pub fn unmet(&self) -> Vec<String> {
        let (mut data, mut ends, mut ids) = (vec![], vec![0], vec![]);
        let count = loop {
            match k::ses_checks_unmet(
                &self.rows,
                &self.payloads,
                &self.data,
                &mut data,
                &mut ends,
                &mut ids,
            )
            .unwrap()
            {
                -3 => assert!(grow(&mut data)),
                -1 => assert!(grow(&mut ends) | grow(&mut ids)),
                n => break usize::try_from(n).unwrap(),
            }
        };
        ids.into_iter()
            .take(count)
            .map(|id| {
                let i = id as usize;
                String::from_utf8(data[ends[i] as usize..ends[i + 1] as usize].to_vec()).unwrap()
            })
            .collect()
    }
}
