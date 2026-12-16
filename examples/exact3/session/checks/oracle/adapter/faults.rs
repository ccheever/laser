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

    fn error(&self, p: u32, why: Option<&str>) -> String {
        let slot = k::ses_fault_slot(&self.rows, p).unwrap();
        let word = self.field(slot, 1);
        let explanation = why.unwrap_or("").as_bytes();
        let mut dst = vec![0; word.len() + explanation.len() + 64];
        let n =
            k::ses_fault_error(&self.rows, p, word, why.is_some(), explanation, &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        String::from_utf8(dst).unwrap()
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
            let mut word = vec![0; key.len() * 8 + 80];
            let n = k::ses_fault_word(
                op,
                key.as_bytes(),
                kind,
                times.is_some(),
                times.unwrap_or_default(),
                &mut word,
            )
            .unwrap();
            assert_ne!(n, u32::MAX);
            word.truncate(n as usize);
            let (status, headers, body) = response.unwrap_or((0, &[], &[]));
            let header_bytes: usize = headers
                .iter()
                .map(|(name, value)| name.len() + value.len())
                .sum();
            let slot = loop {
                let code = k::ses_fault_save(
                    &mut self.rows,
                    row.try_into().unwrap(),
                    &mut self.payloads,
                    &mut self.data,
                    &word,
                    status.into(),
                    body,
                    headers.len().try_into().unwrap(),
                    header_bytes.try_into().unwrap(),
                )
                .unwrap();
                if code != -1 {
                    assert!(code > 0);
                    break code.try_into().unwrap();
                }
                assert!(grow(&mut self.payloads) | grow(&mut self.data));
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
        loop {
            let retired = k::ses_fault_drain(&mut self.rows).unwrap();
            let p = retired as u32;
            if p == 0 {
                break;
            }
            if retired >> 32 != 0 {
                self.errors.push(self.error(p, None));
            }
            let slot = k::ses_fault_slot(&self.rows, p).unwrap();
            assert!(k::ses_fault_release(&mut self.payloads, slot).unwrap());
        }
        true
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
        k::ses_checks_total(self.carrier).unwrap().try_into().unwrap()
    }

    pub fn take_messages(&mut self) -> Vec<String> {
        let out = self.messages();
        assert!(k::ses_checks_take(&mut self.errors.directory, out.len().try_into().unwrap()).unwrap());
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
        let mut chosen = [0; 2];
        let n = k::ses_fault_select(
            &mut self.rows,
            &self.bytes,
            name.as_bytes(),
            method.is_some(),
            verb,
            &mut chosen,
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
        let p = n.try_into().unwrap();
        let mut pending = k::SesDoor {
            ticket: 0,
            rule: 0,
            reply: 0,
            phase: 0,
            answer: 0,
        };
        let mut send = [0; 2];
        assert!(k::ses_checks_request(&self.rows, ticket, &mut pending, &mut send).unwrap());
        assert_eq!(send[1], u64::from(chosen[1]));
        let reply = match chosen[0] {
            8 => self.response(send[1].try_into().unwrap()),
            kind => failure_reply(kind, name),
        };
        let answer = door(send[0], reply.clone());
        let event =
            k::ses_checks_complete(&mut self.rows, &mut pending, send[0], answer.is_ok(), 1)
                .unwrap();
        assert!(event >= 0);
        if event == 0 {
            self.errors.push(self.error(p, Some(&answer.unwrap_err())));
        } else {
            self.hits.push(
                event.try_into().unwrap(),
                Hit {
                    work: answer.unwrap(),
                    reply,
                },
            );
        }
        true
    }

    pub fn unmet(&self) -> Vec<String> {
        let mut p = 0;
        let mut data = vec![];
        let mut ends = vec![0];
        loop {
            p = k::ses_fault_next(&self.rows, p).unwrap();
            if p == 0 {
                break;
            }
            data.extend(self.error(p, None).into_bytes());
            ends.push(data.len().try_into().unwrap());
        }
        let mut ids = vec![0; ends.len() - 1];
        assert!(k::ses_fault_order(&data, &ends, &mut ids).unwrap());
        ids.into_iter()
            .map(|id| {
                let i = id as usize;
                String::from_utf8(data[ends[i] as usize..ends[i + 1] as usize].to_vec()).unwrap()
            })
            .collect()
    }
}
