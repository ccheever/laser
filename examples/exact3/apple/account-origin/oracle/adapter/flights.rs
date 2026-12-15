fn follow_engine(&mut self) -> bool {
    let Some(door) = self.door.as_mut() else {
        return false;
    };
    let phase = match door.engine().is_some().then(|| door.phase()) {
        None => 0,
        Some(Phase::Outside) => 1,
        Some(Phase::Starting) => 2,
        Some(Phase::Inside) => 3,
        Some(Phase::Closing) => 4,
        Some(Phase::Failed) => 5,
    };
    let generation = door.generation();
    let action =
        crate::k::ao_follow(&mut self.frame, generation, phase, door.read_landed()).unwrap();
    if action & 2 != 0 {
        self.cancel(3, generation, &[], None);
    }
    action & 1 != 0
}

fn retire(&mut self, id: u64, cancel: bool) -> Option<Flight> {
    let slot = crate::k::ao_retire(&mut self.frame, &mut self.rows, id, cancel).unwrap();
    let i = usize::try_from(slot).ok()?;
    self.rows.truncate(self.rows.len() - 2);
    Some(self.in_flight.remove(i))
}

fn cancel(&mut self, reason: u32, current: u64, tickets: &[Ticket], open: Option<&SignInTicket>) {
    let mut i = 0;
    loop {
        let flight = self.in_flight.get(i);
        let ticket = flight
            .and_then(|f| f.ticket)
            .is_some_and(|t| tickets.contains(&t));
        let attempt = flight.and_then(|f| f.attempt.as_ref());
        match crate::k::ao_scan(
            &self.frame,
            &self.rows,
            i as u32,
            reason,
            current,
            ticket,
            attempt.is_some(),
            attempt == open,
        )
        .unwrap()
        {
            0 => break,
            1 => {
                i += 1;
                continue;
            }
            2 => {}
            _ => unreachable!(),
        }
        let id = self.rows[i * 2];
        let flight = self.retire(id, true).unwrap();
        let sent = flight.gate.as_ref().map(|gate| gate.cancel());
        if crate::k::ao_tell_carrier(sent.is_some(), sent.unwrap_or_default()).unwrap() {
            self.carrier.cancel(id);
        }
    }
}
