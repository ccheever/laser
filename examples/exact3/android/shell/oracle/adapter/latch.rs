impl WindowEnd {
    fn complete(&self) {
        let mut waiter = None;
        for step in 0.. {
            match ash::ash_latch(false, step, false, waiter.is_some()).unwrap() {
                0 => break,
                6 => {
                    self.completed
                        .compare_and_swap(&None::<Arc<Instant>>, Some(Arc::new(Instant::now())));
                }
                7 => waiter = self.waiter.swap(None),
                8 => waiter.take().unwrap().unpark(),
                _ => unreachable!(),
            }
        }
    }
    fn wait(&self, deadline: Instant) -> bool {
        let mut request = ash::ash_latch(true, 0, false, false).unwrap();
        let mut remaining = None;
        loop {
            match request {
                1 => {
                    self.waiter.store(Some(Arc::new(thread::current())));
                    request = ash::ash_latch(true, 1, self.completed(), false).unwrap();
                }
                2 => {
                    remaining = deadline.checked_duration_since(Instant::now());
                    request = ash::ash_latch(true, 2, false, remaining.is_some()).unwrap();
                }
                3 => {
                    thread::park_timeout(remaining.take().unwrap());
                    request = ash::ash_latch(true, 1, self.completed(), false).unwrap();
                }
                4 => {
                    self.waiter.store(None);
                    request = ash::ash_latch(true, 3, false, false).unwrap();
                }
                5 => {
                    return self
                        .completed
                        .load()
                        .as_ref()
                        .is_some_and(|at| **at <= deadline)
                }
                _ => unreachable!(),
            }
        }
    }
}
