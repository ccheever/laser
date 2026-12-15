        let selected = self.session.as_ref().and_then(|session| RESOLVE);
        let decide = snapshot_abi::harness::FUNCTION;
        match decide(self.session.is_some(), selected.is_some(), 0, false).unwrap() {
            1 => return Err("session ended".to_owned()),
            2 | 3 => return Err(format!(DIAGNOSTIC)),
            0 => (),
            _ => unreachable!(),
        };
        let mut writes = Vec::new();
        let verdict = self.deliver_action(selected.unwrap(), kind, payload, &mut writes);
        let detail = self.log.refused.last();
        match decide(true, true, u32::from(verdict != Verdict::Accepted), detail.is_some()).unwrap() {
            0 => Ok(()),
            4 => Err(format!("{:?}", detail.unwrap().1)),
            5 => Err(format!("{verdict:?}")),
            _ => unreachable!(),
        }
