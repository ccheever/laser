// The ABI lends initialized backing rows across engine calls. Only the API
// objects and their opaque construction stamps require Rust ownership.
struct PostedPayload {
    event: Event,
    #[cfg(not(exact_core_no_std))]
    wake: Option<(ArmedDeadline, f64)>,
    #[cfg(not(exact_core_no_std))]
    arrival: Option<Arrival>,
}

struct InputQueue {
    ring: ce_bindings::CeInputRing,
    rows: Box<[ce_bindings::CeQueuedInput; QUEUE_BOUND]>,
    payload: Box<[Option<PostedPayload>]>,
}

impl InputQueue {
    fn new() -> Self {
        Self {
            ring: ce_bindings::ce_ring_new().unwrap(),
            rows: Box::new([ce_bindings::CeQueuedInput::default(); QUEUE_BOUND]),
            payload: core::iter::repeat_with(|| None).take(QUEUE_BOUND).collect(),
        }
    }

    fn len(&self) -> usize {
        self.ring.count as usize
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn at(&self, index: u32) -> Option<usize> {
        let row = ce_bindings::ce_ring_read(self.ring, &self.rows[..], index).unwrap();
        row.event.checked_sub(1).map(|id| id as usize)
    }

    fn front(&self) -> Option<&PostedPayload> {
        Some(self.payload[self.at(0)?].as_ref().unwrap())
    }

    #[cfg(all(exact_canvas_draw, feature = "canvas-draw", not(exact_core_no_std)))]
    fn front_mut(&mut self) -> Option<&mut PostedPayload> {
        let id = self.at(0)?;
        Some(self.payload[id].as_mut().unwrap())
    }

    fn iter(&self) -> impl Iterator<Item = &PostedPayload> {
        (0..self.len()).map(|i| self.payload[self.at(i as u32).unwrap()].as_ref().unwrap())
    }

    fn pop_front(&mut self) -> Option<QueuedInput> {
        let row = ce_bindings::ce_ring_take(&mut self.ring, &mut self.rows[..]).unwrap();
        let id = row.event.checked_sub(1)? as usize;
        let payload = self.payload[id].take().unwrap();
        #[cfg(not(exact_core_no_std))]
        let order = match row.order {
            0 => clock_arm::PostedOrder::Arrival,
            1 => clock_arm::PostedOrder::Worker(f64::from_bits(row.worker_ms)),
            2 => clock_arm::PostedOrder::Untimed,
            3 => clock_arm::PostedOrder::Replay,
            _ => unreachable!(),
        };
        Some(QueuedInput {
            arrival_ms: (row.present != 0).then(|| f64::from_bits(row.arrival_ms)),
            event: payload.event,
            #[cfg(exact_native)]
            secure: row.secure != 0,
            #[cfg(not(exact_core_no_std))]
            captured: row.captured != 0,
            #[cfg(not(exact_core_no_std))]
            wake: (row.wake != 0).then(|| payload.wake.unwrap()),
            #[cfg(not(exact_core_no_std))]
            arrival: (row.arrival != 0).then(|| payload.arrival.unwrap()),
            #[cfg(not(exact_core_no_std))]
            order,
        })
    }

    fn drain(&mut self, _: core::ops::RangeFull) -> impl Iterator<Item = QueuedInput> + '_ {
        core::iter::from_fn(move || self.pop_front())
    }

    fn clear(&mut self) {
        self.drain(..).for_each(drop)
    }

    fn push_back(&mut self, item: QueuedInput) {
        let id = ce_bindings::ce_ring_vacancy(self.ring).unwrap();
        let mut row = ce_bindings::CeQueuedInput {
            event: id,
            arrival_ms: item.arrival_ms.map_or(0, f64::to_bits),
            present: item.arrival_ms.is_some() as u8,
            #[cfg(exact_native)]
            secure: item.secure as u8,
            ..Default::default()
        };
        #[cfg(not(exact_core_no_std))]
        {
            row.captured = item.captured as u8;
            row.arrival = item.arrival.as_ref().map_or(0, |_| id);
            row.wake = item.wake.as_ref().map_or(0, |_| id);
            (row.order, row.worker_ms) = match item.order {
                clock_arm::PostedOrder::Arrival => (0, 0),
                clock_arm::PostedOrder::Worker(ms) => (1, ms.to_bits()),
                clock_arm::PostedOrder::Untimed => (2, 0),
                clock_arm::PostedOrder::Replay => (3, 0),
            };
        }
        let grant = ce_bindings::ce_ring_post(&mut self.ring, &mut self.rows[..], &row).unwrap();
        assert_ne!(grant, 0, "caller reserved capacity");
        assert_eq!(grant, id);
        let payload = PostedPayload {
            event: item.event,
            #[cfg(not(exact_core_no_std))]
            wake: item.wake,
            #[cfg(not(exact_core_no_std))]
            arrival: item.arrival,
        };
        assert!(self.payload[(grant - 1) as usize].replace(payload).is_none());
    }

    fn extend(&mut self, items: impl IntoIterator<Item = QueuedInput>) {
        for item in items {
            self.push_back(item);
        }
    }
}

impl Drop for InputQueue {
    fn drop(&mut self) {
        self.clear();
    }
}
