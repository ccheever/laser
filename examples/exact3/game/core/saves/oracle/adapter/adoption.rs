impl AdoptOutcome {
    const fn tag(&self) -> u32 {
        match self {
            Self::Continued => 0,
            Self::Restored(_) => 1,
            Self::Restarted(_) => 2,
        }
    }
    pub fn as_str(&self) -> &'static str {
        // K chooses and writes the label on every call. Intern only its storage.
        static LABELS: [std::sync::OnceLock<String>; 3] = [const { std::sync::OnceLock::new() }; 3];
        let mut bytes = [0; 32];
        let tag = self.tag();
        let n = crate::ks::gc_saves_label(tag, &mut bytes).unwrap();
        let text = std::str::from_utf8(&bytes[..n as usize]).unwrap();
        let entry = LABELS[usize::try_from(tag).unwrap()].get_or_init(|| text.to_owned());
        assert_eq!(text, entry);
        entry.as_str()
    }
    pub fn refusal(&self) -> Option<&str> {
        if !crate::ks::gc_saves_payload(self.tag(), 2).unwrap() {
            return None;
        }
        let Self::Restarted(s) = self else {
            unreachable!()
        };
        Some(s)
    }
    pub fn report(&self) -> Option<&LoadReport> {
        if !crate::ks::gc_saves_payload(self.tag(), 1).unwrap() {
            return None;
        }
        let Self::Restored(report) = self else {
            unreachable!()
        };
        Some(report)
    }
}

fn wire(d: &crate::Description) -> Vec<u8> {
    let mut w = Writer::new();
    w.u32(d.tick_rate);
    w.u64(d.chance);
    d.content.encode(&mut w);
    d.arguments.encode(&mut w);
    for group in [&d.columns, &d.resources] {
        w.len(group.len());
        for (id, shape) in group {
            w.u64(*id);
            shape.encode(&mut w);
        }
    }
    w.into_bytes()
}

impl Sim {
    pub fn adopt_save<G: Game>(
        bytes: &[u8],
        now: Identity,
        content: Option<&crate::Content>,
    ) -> Result<(Sim, AdoptOutcome), AdoptRefusal> {
        use crate::ks as k;
        let mut old = Identity {
            logic: 0,
            content: 0,
        };
        let mut candidate = None;
        let mut reason = String::new();
        let (mut saved, mut current, mut records, mut fields) = (vec![], vec![], vec![], vec![]);
        let mut action = 0;
        let mut ok = true;
        loop {
            let r = k::gc_saves_step(
                action,
                ok,
                old.logic,
                old.content,
                now.logic,
                now.content,
                &saved,
                &current,
                &records,
                &fields,
            )
            .unwrap();
            action = r.action;
            ok =
                match action {
                    1 => match Sim::inspect(bytes) {
                        Ok(h) => {
                            old = h.identity;
                            saved = wire(&h.description);
                            true
                        }
                        Err(e) => {
                            reason = e.to_string();
                            false
                        }
                    },
                    2 => G::registration().accepts_identity(old, now),
                    3 => match Sim::load_reported_with::<G>(bytes, content) {
                        Ok(result) => {
                            candidate = Some(result);
                            true
                        }
                        Err(e) => {
                            reason = e.to_string();
                            false
                        }
                    },
                    4 => {
                        current = wire(&Sim::describe::<G>());
                        let report = &candidate.as_ref().unwrap().1;
                        records.extend(report.records.iter().flat_map(|x| {
                            [
                                x.id,
                                #[cfg(debug_assertions)]
                                x.visited,
                                #[cfg(not(debug_assertions))]
                                0,
                                x.migrated,
                                x.changed,
                                x.defaulted,
                                x.removed,
                            ]
                        }));
                        fields.extend(report.fields.iter().flat_map(|x| {
                            [x.id, u64::from(x.tag), x.changed, x.defaulted, x.removed]
                        }));
                        true
                    }
                    5 => return Ok((candidate.unwrap().0, AdoptOutcome::Continued)),
                    6 => {
                        let (sim, report) = candidate.unwrap();
                        return Ok((sim, AdoptOutcome::Restored(report)));
                    }
                    7 | 8 => {
                        if action == 8 {
                            let mut text = [0; 256];
                            let n = k::gc_saves_refusal(
                                old.logic,
                                old.content,
                                now.logic,
                                now.content,
                                &mut text,
                            )
                            .unwrap();
                            reason = String::from_utf8(text[..n as usize].to_vec()).unwrap();
                        }
                        return Err(AdoptRefusal {
                            reason,
                            saved_identity: r.known.then_some(old),
                            identity_changed: r.changed,
                        });
                    }
                    _ => unreachable!(),
                };
        }
    }
}
