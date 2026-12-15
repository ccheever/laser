use crate::{data::encode, events as k};
fn edges(values: &[Edge]) -> Vec<u8> {
    let mut w = Writer::new();
    w.len(values.len());
    for (pl, n) in values {
        pl.encode(&mut w);
        n.encode(&mut w);
    }
    w.into_bytes()
}

impl Input {
    pub(crate) fn finish_tick(&mut self) {
        let ps = self.presses_mut();
        let data = encode(ps);
        let done = edges(self.consumed.get_mut());
        let mut dst = vec![0; data.len()];
        let n = k::gc_input_finish_tick(&data, &done, &mut dst).unwrap();
        *self.presses_mut() = crate::data::decode(&dst[..n as usize]).unwrap();
        self.consumed.get_mut().clear();
    }

    pub(crate) fn check_press(&self, e: &InputEvent) -> Result<(), crate::sim::Refused> {
        if let InputKind::Pressed(name) = &e.kind {
            let mut w = Writer::new();
            self.pending.presses.encode(&mut w);
            self.pending.queue.encode(&mut w);
            match k::gc_input_check_press(
                w.as_bytes(),
                e.player.0,
                name.as_bytes(),
                self.event_fault(),
            )
            .unwrap()
            {
                0 => {}
                1 => {
                    return Err(crate::sim::Refused::PressLimit {
                        player: e.player,
                        action: name.clone(),
                    })
                }
                _ => unreachable!(),
            }
        }
        Ok(())
    }

    pub(crate) fn push(&mut self, event: InputEvent) -> usize {
        let fault = self.event_fault();
        if let Some((slot, p)) = event.kind.pointer_sample() {
            let index = |s: Option<ContactSlot>| s.map_or(2, |x| x as u32);
            self.moves.retain(|e| {
                let Some((old, q)) = e.kind.pointer_sample() else {
                    return true;
                };
                !k::gc_events_supersedes(
                    event.at.0,
                    e.at.0,
                    event.player.0,
                    e.player.0,
                    p.view,
                    q.view,
                    index(slot),
                    index(old),
                    fault,
                )
                .unwrap()
            });
        }
        let q = &mut self.pending.queue;
        let ticks: Vec<_> = q.iter().map(|e| e.at.0).collect();
        let tags: Vec<_> = q
            .iter()
            .map(|e| {
                if matches!(e.kind, InputKind::Arguments(_)) {
                    4
                } else {
                    0
                }
            })
            .collect();
        let result = k::gc_events_insertion(&ticks, &tags, event.at.0).unwrap();
        q.insert(result as u32 as usize, event);
        (result >> 32) as usize
    }
}

impl PlayerInput<'_> {
    pub const MAX_WINDOW: u32 = 60;
    pub const MAX_ACTIONS: usize = 256;

    pub fn pressed(&self, action: &str) -> bool {
        #[cfg(debug_assertions)]
        self.input.tapped(self.player, action, None);
        k::gc_player_input_pressed(
            &edges(&self.input.pressed),
            self.player.0,
            action.as_bytes(),
        )
        .unwrap()
    }
    pub fn released(&self, action: &str) -> bool {
        k::gc_player_input_released(
            &edges(&self.input.released),
            self.player.0,
            action.as_bytes(),
        )
        .unwrap()
    }
    #[track_caller]
    pub fn held(&self, action: &str) -> bool {
        #[cfg(debug_assertions)]
        self.input
            .tapped(self.player, action, Some(std::panic::Location::caller()));
        k::gc_player_input_held(
            &encode(&self.input.pending.held),
            self.player.0,
            action.as_bytes(),
        )
        .unwrap()
    }
    pub fn axis(&self, name: &str) -> [f32; 2] {
        let v = k::gc_player_input_axis(
            &encode(&self.input.pending.held),
            self.player.0,
            name.as_bytes(),
        )
        .unwrap();
        [f32::from_bits(v as u32), f32::from_bits((v >> 32) as u32)]
    }
    pub fn pressed_within(&self, action: &str, ticks: u32) -> bool {
        let ps = &self.input.pending.presses;
        #[cfg(debug_assertions)]
        let ps = self.input.volatile.as_ref().unwrap_or(ps);
        match k::gc_player_input_pressed_within(
            &encode(ps),
            &edges(&self.input.consumed.borrow()),
            self.player.0,
            action.as_bytes(),
            self.input.tick.0,
            ticks,
        )
        .unwrap()
        {
            0 => false,
            1 => true,
            2 => panic!("window {ticks} exceeds {}", Self::MAX_WINDOW),
            _ => unreachable!(),
        }
    }
    pub fn consume(&self, action: &str) {
        let mut c = self.input.consumed.borrow_mut();
        let data = edges(&c);
        let mut dst = vec![0; data.len() + 5 + action.len()];
        let n =
            k::gc_player_input_consume(&data, self.player.0, action.as_bytes(), &mut dst).unwrap();
        let mut r = Reader::new(&dst[..n as usize]);
        c.clear();
        for _ in 0..r.len().unwrap() {
            c.push((
                Player::decode(&mut r).unwrap(),
                String::decode(&mut r).unwrap(),
            ));
        }
    }
}
