        #[cfg(exact_core_no_std)]
        {
            #[cfg(exact_native)]
            let mut secure = _secure;
            #[cfg(not(exact_native))]
            let secure = false;
            let mut scheduled = false;
            let mut arrival_ms = None;
            let mut prior = 0;
            let size = self.queue.len().try_into().unwrap();
            loop {
                prior = ce_bindings::ce_enqueue(
                    prior, size, cfg!(exact_native), secure, DATA, scheduled,
                    matches!(event, Event::Clock { .. }), self.timing.clock.is_some(),
                ).unwrap();
                match prior {
                    #[cfg(exact_native)]
                    1 => secure = self.secure(&event),
                    2 => scheduled = self.links.data.is_some_and(|links| links.has_schedule()),
                    3 => arrival_ms = Some(self.timing.clock.as_mut().unwrap()()),
                    4 => {
                        self.queue.push_back(QueuedInput {
                            arrival_ms,
                            event,
                            #[cfg(exact_native)]
                            secure,
                        });
                        return Verdict::Queued;
                    }
                    5 => return Verdict::QueueFull,
                    other => panic!("bad enqueue action {other}"),
                }
            }
        }
    }
