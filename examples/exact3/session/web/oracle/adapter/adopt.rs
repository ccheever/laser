        let tag = match prepared {
            Prepared::Source { .. } => 1,
            Prepared::Design { .. } => 2,
            Prepared::Reopen { .. } => 3,
        };
        let action = k::sw_decide(tag, accept).unwrap();
        let mut prepared = Some(prepared);
        let mut key = Some(key);
        let mut input = input;
        let mut baseline = None;
        let mut shift = None;
        let mut file = None;
        let mut text = None;
        let mut op = 0;
        loop {
            op = k::sw_adopt(action, op).unwrap();
            match op {
                1 => {
                    let Some(Prepared::Source { checked, file: f, text: t, shift: s }) = prepared.take()
                        else { unreachable!() };
                    self.design.accept_source(checked)
                        .expect("the serialized offer holds the current source revision");
                    (file, text, shift) = (Some(f), Some(t), Some(s));
                }
                2 => {
                    let Some(Prepared::Design { checked, file: f }) = prepared.take()
                        else { unreachable!() };
                    text = Some(checked.design().to_owned());
                    file = Some(f);
                    self.design.accept_token_edit(checked)
                        .expect("the serialized offer holds the current design revision");
                }
                3 => {
                    let Some(Prepared::Reopen { next, file: f, text: t, publication }) = prepared.take()
                        else { unreachable!() };
                    self.design = *next;
                    (file, text, baseline) = (Some(f), Some(t), Some(publication));
                }
                4 => {
                    self.launch_key.clone_from(key.as_ref().unwrap());
                    self.launched_design.clone_from(text.as_ref().unwrap());
                }
                5 => self.sources.accept(file.as_ref().unwrap(), text.as_ref().unwrap()),
                6 => self.shifts.push(shift.take().unwrap()),
                7 => self.current_design = text.take().unwrap(),
                8 => self.launched_sources = self.sources.clone(),
                9 => self.shifts.clear(),
                10 => {
                    build::edited(&mut self.build, key.take().unwrap(), input.take(), baseline.is_some());
                    assert_eq!(self.tick(3, id, at), id);
                    self.at = self.live();
                    self.refresh_revision();
                }
                11 => return self.settle_offer(id, true, Some(url), baseline, port),
                12 => {
                    assert_eq!(self.tick(4, id, at), id);
                    return self.refuse_offer(id);
                }
                _ => unreachable!()
            }
        }
