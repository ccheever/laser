use crate::{refusal, Failed, HostTime, Refusal};
use laser_host_binding::ffi as k;
use std::num::NonZeroU32;

// Only foreign device objects live outside K. Slot numbers, order, queue
// capacity, text, stamps, release flags and commit decisions all come from K.
pub struct InputQueue<E> {
    state: Box<[u8]>,
    devices: [Option<E>; MAX_INPUTS_WITH_LOSS],
    #[cfg(all(test, debug_assertions))]
    pub(super) fault: crate::mutations::QueueFault,
}
// A tick borrows a contiguous slice of owned Messages. Return moved
// payloads unless K actually released the delivered prefix.
struct Delivery<'a, E> {
    slots: &'a mut [Option<E>],
    ids: Vec<usize>,
    messages: Vec<(HostTime, Message<E>)>,
    committed: bool,
}
impl<E> Drop for Delivery<'_, E> {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        let mut ids = self.ids.iter();
        for (_, msg) in self.messages.drain(..) {
            if let Message::Device { event, .. } = msg {
                self.slots[*ids.next().unwrap()] = Some(event);
            }
        }
    }
}
impl<E> Default for InputQueue<E> {
    fn default() -> Self {
        Self {
            state: vec![0; 66916].into_boxed_slice(),
            devices: std::array::from_fn(|_| None),
            #[cfg(all(test, debug_assertions))]
            fault: Default::default(),
        }
    }
}
fn check(code: u32) -> Result<(), Refusal> {
    if code == 0 {
        Ok(())
    } else {
        Err(refusal(code, ""))
    }
}
impl<E> InputQueue<E> {
    pub fn occupancy(&self) -> Occupancy {
        let n = k::gh_occupancy(&self.state).unwrap();
        Occupancy {
            entries: n.entries as _,
            post_bytes: n.post_bytes as _,
        }
    }
    pub fn is_empty(&self) -> bool {
        k::gh_is_empty(&self.state).unwrap()
    }
    pub fn release_devices(&mut self, physical: impl Fn(&E) -> bool) {
        for i in 0..self.occupancy().entries as u32 {
            let m = k::gh_peek(&self.state, i).unwrap();
            if m.tag == 0 {
                let yes = physical(self.devices[m.event as usize].as_ref().unwrap());
                k::gh_release_device(&mut self.state, i, yes).unwrap();
            }
        }
    }
    pub fn snapshot(&mut self) -> Result<Vec<u8>, Refusal> {
        let mut bytes = vec![0; 65797];
        let n = k::gh_snapshot(&mut self.state, &mut bytes).unwrap();
        if n == 0 {
            return Err(refusal(1, ""));
        }
        bytes.truncate(n as _);
        Ok(bytes)
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Refusal> {
        let mut q = Self::default();
        // Keep one byte beyond the largest envelope. K checks the bound.
        let limit = 1 + 4 * MAX_INPUTS_WITH_LOSS + MAX_POST_BYTES;
        check(k::gh_restore(&mut q.state, &bytes[..bytes.len().min(limit + 1)]).unwrap())?;
        Ok(q)
    }
    pub fn admit(&mut self, input: Input<'_, E>) -> Result<(), Refusal> {
        #[cfg(all(test, debug_assertions))]
        if self.fault.allows_extra(&input) {
            if let Input::Post { at, text } = input {
                return check(
                    k::gh_take(
                        &mut self.state,
                        at.0,
                        1,
                        0,
                        false,
                        &text.as_bytes()[..text.len().min(MAX_POST_BYTES + 1)],
                        65,
                    )
                    .unwrap(),
                );
            }
        }
        let status = match input {
            Input::Device { at, event } => return self.device(at, event, false),
            Input::Post { at, text } => k::gh_admit(
                &mut self.state,
                at.0,
                1,
                0,
                &text.as_bytes()[..text.len().min(MAX_POST_BYTES + 1)],
            ),
            Input::Focus { at, focused } => {
                k::gh_admit(&mut self.state, at.0, 2 + u32::from(focused), 0, &[])
            }
        };
        check(status.unwrap())
    }
    pub fn admit_released(&mut self, at: HostTime, event: E) -> Result<(), Refusal> {
        self.device(at, event, true)
    }
    fn device(&mut self, at: HostTime, event: E, released: bool) -> Result<(), Refusal> {
        let id = k::gh_free_slot(&self.state).unwrap();
        let status = if released {
            k::gh_admit_released(&mut self.state, at.0, id.into())
        } else {
            k::gh_admit(&mut self.state, at.0, 0, id.into(), &[])
        };
        check(status.unwrap())?;
        self.devices[id as usize] = Some(event);
        Ok(())
    }
    pub fn run(
        &mut self,
        began: HostTime,
        hz: NonZeroU32,
        n: u8,
        tick: impl FnMut(u8, &[(HostTime, Message<E>)]) -> Result<(), Refusal>,
    ) -> Result<Counts, Failed> {
        self.run_until(began, hz, n, tick, || false)
    }
    #[cfg(all(test, debug_assertions))]
    fn prepare_fault(&mut self, n: u8) -> Counts {
        let mut counts = Counts::default();
        // Exercise the fixture's original fault hooks over the K slot order.
        let range = 8 + self.state[1] as usize..8 + self.state[0] as usize;
        let mut indices: Vec<_> = self.state[range.clone()]
            .iter()
            .map(|&event| {
                (
                    HostTime(0),
                    Message::Device {
                        event,
                        released: false,
                    },
                )
            })
            .collect();
        self.fault.prepare(n, &mut indices, &mut counts);
        for (index, (_, msg)) in self.state[range].iter_mut().zip(indices) {
            if let Message::Device { event, .. } = msg {
                *index = event
            }
        }
        counts
    }
    pub fn run_until(
        &mut self,
        began: HostTime,
        hz: NonZeroU32,
        n: u8,
        mut tick: impl FnMut(u8, &[(HostTime, Message<E>)]) -> Result<(), Refusal>,
        mut stop: impl FnMut() -> bool,
    ) -> Result<Counts, Failed> {
        #[cfg(all(test, debug_assertions))]
        let injected = self.prepare_fault(n);
        let mut r = k::gh_begin(&mut self.state, began.0, hz.get(), n.into()).unwrap();
        check(r.error)?;
        #[cfg(all(test, debug_assertions))]
        if n == 0 {
            return Ok(injected);
        }
        let counts = |r: &k::GhRun| Counts {
            admitted: r.admitted as _,
            clamped: r.clamped as _,
        };
        let mut delivery = Delivery {
            slots: &mut self.devices,
            ids: Vec::new(),
            messages: Vec::new(),
            committed: false,
        };
        while k::gh_batch(&self.state, &mut r).unwrap() {
            for i in r.start..r.end {
                let m = k::gh_peek(&self.state, i).unwrap();
                let msg = match m.tag {
                    0 => {
                        delivery.ids.push(m.event as usize);
                        Message::Device {
                            event: delivery.slots[m.event as usize].take().unwrap(),
                            released: m.released,
                        }
                    }
                    1 => {
                        let s = &self.state[m.start as usize..][..m.length as usize];
                        Message::Post(std::str::from_utf8(s).unwrap().into())
                    }
                    2 | 3 => Message::Focus(m.tag == 3),
                    _ => unreachable!(),
                };
                delivery.messages.push((HostTime(m.stamp), msg));
            }
            let batch = &delivery.messages[r.start as usize..r.end as usize];
            #[cfg(all(test, debug_assertions))]
            self.fault.repeat(r.offset as _, batch, &mut tick)?;
            let result = tick(r.offset as _, batch);
            k::gh_finish_tick(&mut self.state, &mut r, u32::from(result.is_err())).unwrap();
            if let Err(why) = result {
                return Err(Failed {
                    inputs: counts(&r),
                    why,
                });
            }
            if stop() {
                break;
            }
        }
        k::gh_finish_run(&mut self.state, &r).unwrap();
        delivery.committed = true;
        Ok(counts(&r))
    }
}
