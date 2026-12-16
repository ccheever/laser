def adapt(s):
    def replace(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    replace('let lit = schedule.is_some() || self.post.is_some_and(|(_, h)| h.filter.is_some());','''let mut header = crate::frame_contract::RcLookReport::default();
        let ticket = seat.frame_ticket;
        let route = crate::frame_contract::rc_frame_report_open(&mut header,
            &self.frame_slots[ticket as u32 as usize], self.id(view).0, (ticket >> 32) as u32,
            view.looks().serial(), self.frame_hooks, schedule.is_some(), self.blended.is_some(),
            self.culling.is_some(), sim.tick().0, phase.to_bits(), facts.pixels[0], facts.pixels[1],
            facts.pixel.is_some()).unwrap();
        assert_ne!(route, 0, "stale report seat");''')
    replace('        let phased = lit && self.blended.is_some();\n','')
    replace('let pixel_grid = facts.pixel.map(|_| (math.virtual_size(), math.viewport()));',
            'let pixel_grid = (header.pixel_grid != 0).then(|| (math.virtual_size(), math.viewport()));')
    replace('''            tick: sim.tick(),
            phase,
            pixels: facts.pixels,''','''            tick: Tick(header.tick),
            phase: f32::from_bits(header.phase),
            pixels: [header.width, header.height],''')
    a=s.index('                    if let Some(hooks) = self.culling {')
    b=s.index('\n                }',a)
    return s[:a]+'''                    match route {
                        1 => slot.producer.draw(pass.role, &mut counted),
                        2 => self.blended.as_ref().unwrap().1.count(slot, &mut counted),
                        4 | 5 => (self.culling.unwrap().report)(self, slot, &mut counted, math.matrix(), route == 5),
                        _ => unreachable!(),
                    }'''+s[b:]
