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
    slots: Vec<(Vec<u8>, Option<Reply>)>,
    pub hits: Vec<Hit>,
    pub carrier_asks: usize,
    pub errors: Vec<String>,
    #[cfg(test)]
    counts: tests::Counts,
}

impl Table {
    fn error(&self, p: u32, why: Option<&str>) -> String {
        let i = k::ses_fault_slot(&self.rows, p).unwrap() as usize;
        let word = &self.slots[i].0;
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
                Some(Reply::Response {
                    status: *status,
                    headers: headers.clone(),
                    body: body.as_bytes().to_vec(),
                }),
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
        let slot = self.slots.len().try_into().unwrap();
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
                slot,
            )
            .unwrap();
            if code != -1 {
                break code;
            }
            self.rows.resize(self.rows.len() * 2 + 64, 0);
            self.bytes.resize(self.bytes.len() * 2 + 32, 0);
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
            self.slots.push((word, response));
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
            let slot = k::ses_fault_slot(&self.rows, p).unwrap() as usize;
            self.slots[slot] = Default::default();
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
        let reply = match chosen[0] {
            8 => self.slots[chosen[1] as usize].1.as_ref().unwrap().clone(),
            kind => failure_reply(kind, name),
        };
        let answer = door(reply.clone());
        let event = k::ses_fault_finish(&mut self.rows, p, answer.is_ok()).unwrap();
        if event == 0 {
            self.errors.push(self.error(p, Some(&answer.unwrap_err())));
        } else {
            assert_eq!(event as usize, self.hits.len() + 1);
            self.hits.push(Hit {
                work: answer.unwrap(),
                reply,
            });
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
