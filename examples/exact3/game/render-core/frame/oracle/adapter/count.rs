        let mut totals = k::rc_renderer_report(passes.len().try_into().unwrap(), self.last_sync).unwrap();
        let mut pos = [0; 4];
        let slots = self.slots.len().try_into().unwrap();
        let scope_count = scopes.len().try_into().unwrap();
        let (mut records, mut visit, mut draws) = (0, 0, 0);
        loop {
            let action = k::rc_report_next(&mut pos, &mut totals, slots, scope_count,
                                          records, visit, draws).unwrap();
            if action == 4 { break; }
            assert!((1..=3).contains(&action), "invalid report completion");
            let slot = &self.slots[pos[0] as usize];
            let scope = &scopes[pos[1] as usize];
            match action {
                1 => {
                    records = slot.store.len(*scope);
                    visit = k::rc_report_visit(records, slot.registered.report_empty).unwrap();
                }
                2 => {
                    draws = 0;
                    let pass = &passes[pos[2] as usize];
                    if pass.clear_only || !slot.registered.draws(pass, all) { continue; }
DRAW_LOAN
                }
                3 => {
REPORT_LOAN
                }
                _ => unreachable!(),
            }
        }
        report.totals = Totals {
            records: totals.records, draws: totals.draws,
            passes: totals.passes, bytes_uploaded: totals.bytes_uploaded,
        };
