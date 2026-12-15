use crate::ffi;

pub(crate) fn hold(s: &mut Session<impl crate::ViewStorage>) {
    let held = match ffi::gs_checkpoint(false, s.sim.is_some(), false).unwrap() {
        0 => None,
        1 => {
            let sim = s.sim.as_mut().unwrap();
            sim.hold_confirmation();
            Some(sim.checkpoint())
        }
        _ => unreachable!(),
    };
    queue(s).checkpoint = held;
}
pub(crate) fn rewind(s: &mut Session<impl crate::ViewStorage>) -> Result<(), Refusal> {
    queue(s);
    let q = of(&mut s.queue).unwrap();
    if ffi::gs_checkpoint(true, s.sim.is_some(), q.checkpoint.is_some()).unwrap() == 0 {
        return Err(refusal::nothing_held());
    }
    let held = q.checkpoint.as_ref().unwrap();
    #[cfg(any(debug_assertions, exact_sound_seed = "simulation"))]
    {
        q.simulated = held.tick().0;
    }
    s.sim
        .as_mut()
        .unwrap()
        .restore(held)
        .map_err(refusal::refused_error)
}
impl Deliveries {
    fn deliver(&mut self, sim: &mut Sim) {
        let now = sim.lifetime();
        let plan = ffi::gs_delivery(
            self.history,
            self.next,
            self.delivery.is_some(),
            self.delivery.as_ref().is_some_and(|(l, _)| l == now),
            seeded!(self, Seed::QuietLoad),
            cfg!(exact_sound_seed = "simulation") || seeded!(self, Seed::Early),
            seeded!(self, Seed::SingleSlot),
            seeded!(self, Seed::Retag),
        )
        .unwrap();
        self.history = plan.history;
        if plan.replace != 0 {
            let entry = ffi::gs_delivery_entry(&plan, 0, true).unwrap();
            self.numbers.push(plan.number);
            self.held.push(Entry::Replaced {
                old: entry.previous,
                new: entry.history,
            });
        }
        if plan.reset != 0 {
            self.delivery = Some((now.clone(), Delivery::new(now)));
        }
        let out = match plan.early {
            #[cfg(any(debug_assertions, exact_sound_seed = "simulation"))]
            1 => self.early(sim),
            0 => sim
                .deliver(&mut self.delivery.as_mut().unwrap().1, Policy::Live)
                .expect(MADE),
            _ => unreachable!(),
        };
        #[cfg(debug_assertions)]
        let out: Vec<_> = out
            .into_iter()
            .filter(|o| match self.seed {
                Some(Seed::Keep(keep)) => keep(o),
                _ => true,
            })
            .collect();
        if plan.clear != 0 {
            self.numbers.clear();
            self.held.clear();
        }
        for (i, out) in out.into_iter().enumerate() {
            let entry = ffi::gs_delivery_entry(&plan, i.try_into().unwrap(), false).unwrap();
            assert_eq!(entry.token as usize, i);
            self.numbers.push(plan.number);
            self.held.push(Entry::Out {
                history: entry.history,
                out,
            });
        }
        if plan.retag != 0 {
            for entry in &mut self.held {
                if let Entry::Out { history, .. } = entry {
                    *history = ffi::gs_entry_history(&plan, *history, true).unwrap();
                }
            }
        }
        self.next = plan.next;
        self.trim();
    }
    #[cfg(any(debug_assertions, exact_sound_seed = "simulation"))]
    fn early(&mut self, sim: &mut Sim) -> Vec<Outbound> {
        let simulated = std::mem::replace(&mut self.simulated, sim.tick().0);
        let mut probe = sim.checkpoint().open();
        let _ = probe.confirm(Tick(ffi::gs_confirm_before(probe.tick().0).unwrap()));
        let mut fresh = Delivery::new(probe.lifetime());
        probe
            .deliver(&mut fresh, Policy::Live)
            .expect(MADE)
            .into_iter()
            .filter(|o| {
                let tick = match o {
                    Outbound::Cue(c) => Some(c.key.tick.0),
                    _ => None,
                };
                ffi::gs_cue_eligible(tick.is_some(), tick.unwrap_or_default(), simulated).unwrap()
            })
            .collect()
    }
    pub(crate) fn reader(&mut self) -> Reader {
        let count = self.readers.len().try_into().unwrap();
        self.readers.push(0);
        let index = ffi::gs_subscribe(&mut self.readers, count, self.next).unwrap();
        assert_ne!(index, u32::MAX);
        Reader {
            index: index as usize,
            owner: self.owner.clone(),
        }
    }
}
