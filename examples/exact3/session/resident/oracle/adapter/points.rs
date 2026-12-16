    fn resident_calls(&self, cursor: usize) -> (Vec<resident_k::SesResidentCall>, Vec<u8>) {
        let mut data = Vec::new();
        let mut calls = Vec::with_capacity(cursor);
        for (at, record) in &self.between[..cursor] {
            let start = data.len();
            let op = record.call();
            if let Some(call) = op {
                data.extend(format!("{:?}", (at, call)).as_bytes());
            }
            let tag = match record {
                Between::Call { .. } => 0,
                Between::Resize(..) => 1,
                Between::ResetPresentation => 2,
            };
            calls.push(resident_k::SesResidentCall {
                entry: resident_k::SesBetween { turn: *at as u64, tag, ..Default::default() },
                op: if matches!(op, Some(Op::Studio { .. })) { 5 } else { 0 },
                start: start.try_into().unwrap(),
                size: (data.len()-start).try_into().unwrap(),
                serial: 0,
            });
        }
        (calls, data)
    }

    fn checkpoint_parts(&self, n: usize, cursor: usize) -> (u64, u64) {
        let prior = self.digests[n];
        let (calls, data) = self.resident_calls(cursor);
        let p = resident_k::ses_resident_checkpoint(prior.turns, prior.digest, &calls, cursor.try_into().unwrap(), &data).unwrap();
        (p.turns, p.digest)
    }
