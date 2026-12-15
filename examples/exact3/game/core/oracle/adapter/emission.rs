    fn leaving(&self, event: u32, cue: Option<CueKind>) {
        let mut text = [0; 128];
        let mut answer = 0;
        loop {
            let plan = crate::gc::gc_world_emission(
                event, answer, self.store.frozen(), &mut text,
            ).unwrap();
            match plan.action {
                1 => {
                    answer = 1 + u32::from(self.schema.has_cue(cue.unwrap()));
                    continue;
                }
                2 => self.store.work().add(Count::Messages, 1),
                3 => self.store.work().add(Count::Cues, 1),
                4 => {}
                5 => panic!("{}", std::str::from_utf8(&text[..plan.written as usize]).unwrap()),
                6 => {
                    let diagnostic = std::str::from_utf8(&text[..plan.written as usize]).unwrap();
                    let (before, after) = diagnostic.split_at(plan.split as usize);
                    panic!("{before}{}{after}", cue.unwrap().name)
                }
                _ => panic!("invalid emission request"),
            }
            return;
        }
    }
