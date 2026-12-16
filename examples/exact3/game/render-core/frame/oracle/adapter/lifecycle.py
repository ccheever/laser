"""Connect the frame consumers to the scratch session's real lifetime events."""
def install(src):
    def change(file, old, new):
        p = src / (file+'.rs')
        s = p.read_text()
        assert s.count(old)==1, (file,old)
        p.write_text(s.replace(old, new))
    change('renderer', 'pub(crate) struct Seat {', '''pub(crate) struct Seat {
    pub(crate) frame_ticket: u64,''')
    change('renderer', 'pub struct Renderer {', '''pub struct Renderer {
    pub(crate) frame_slots: Vec<crate::frame_contract::RcSeatSlot>,
    pub(crate) frame_hooks: crate::frame_contract::RcPassHooks,''')
    change('renderer', '            post: None,', '''            post: None,
            frame_slots: Vec::new(),
            frame_hooks: Default::default(),''')
    change('renderer', '            if hooks.filter.is_some() {', '''            let tag = crate::frame_contract::rc_frame_install_post(&mut self.frame_hooks,
                hooks.filter.is_some(), hooks.scheduled.is_some()).unwrap();
            if tag == 2 || tag == 4 {''')
    change('renderer', 'if hooks.mips || self.layers.is_none() {',
        'if crate::frame_contract::rc_frame_install_layers(&mut self.frame_hooks, hooks.mips).unwrap() {')
    file='renderer/sync'
    change(file, '        let seat = existing.unwrap_or_default();', '''        let mut seat = existing.unwrap_or_default();
        let slots = &mut self.frame_slots;
        let mut ticket = crate::frame_contract::rc_frame_take(slots, id.0, seat.frame_ticket).unwrap();
        if ticket == 0 {
            slots.push(Default::default());
            ticket = crate::frame_contract::rc_frame_take(slots, id.0, seat.frame_ticket).unwrap();
        }
        assert!(ticket != 0 && ticket != u64::MAX, "stale frame read");
        seat.frame_ticket = ticket;''')
    change(file, '        match crate::rc_native::rc_seat_finish(', '        let action=crate::rc_native::rc_seat_finish(')
    change(file, '!seat.schedule.is_empty(),seat.serial.is_some()).unwrap(){', '''!seat.schedule.is_empty(),seat.serial.is_some()).unwrap();
        assert!(crate::frame_contract::rc_frame_publish(&mut self.renderer.frame_slots,
            seat.frame_ticket, action, seat.serial.unwrap_or_default(), seat.epoch).unwrap());
        match action {''')
    change(file, '        let seat = self.seats.remove(ViewKey(view));', '''        let seat = self.seats.remove(ViewKey(view));
        if let Some(old) = &seat {
            assert!(crate::frame_contract::rc_frame_forget(&mut self.frame_slots,old.frame_ticket,view.0).unwrap());
        }''')
    change('frame', '    pub written: u64,', '    pub prefix: crate::frame_contract::RcWriter,')
    change('frame','self.counters.frame_bytes += w.written;', 'self.counters.frame_bytes += w.prefix.written;')
    change('gpu/emit','self.w.commands.push(', 'self.w.push(')
    change('gpu','let mut bytes = w.arena(&image.rgba);\n        w.written += image.rgba.len() as u64;',
           'let mut bytes = w.extend_frame(&image.rgba, 3);')
    change('layers','        let start=w.bytes.len();', '        w.reserve_frame(3, length);\n        let start=w.bytes.len();')
    change('layers','(room, w.written) = (remaining, w.written + length as u64);','room = remaining;')
