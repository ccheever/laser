impl CrashMarkerSlot {
    pub fn mark(&self, now_ms: u64) -> bool {
        self.access(0, now_ms, None)
    }
    pub fn is_armed(&self) -> bool {
        self.access(1, 0, None)
    }
    fn set(&self, marker: Option<CrashMarker>) {
        self.access(2, 0, marker);
    }

    fn access(&self, action: u32, now_ms: u64, mut marker: Option<CrashMarker>) -> bool {
        let mut guard = None;
        let mut poisoned = None;
        let (mut op, mut status, mut present) = (0, 0, false);
        loop {
            op = delivery_k::host::del_slot(action, op, status, present).unwrap();
            status = 0;
            match op {
                1 | 2 => {
                    let result = if op == 1 {
                        self.0.try_lock()
                    } else {
                        self.0.lock().map_err(TryLockError::Poisoned)
                    };
                    match result {
                        Ok(g) => {
                            present = g.is_some();
                            guard = Some(g);
                        }
                        Err(TryLockError::Poisoned(e)) => {
                            status = 1;
                            poisoned = Some(e);
                        }
                        Err(TryLockError::WouldBlock) => status = 2,
                    }
                }
                3 => {
                    let g = poisoned.take().unwrap().into_inner();
                    present = g.is_some();
                    guard = Some(g);
                }
                4 => present = guard.as_ref().unwrap().as_ref().unwrap().mark(now_ms),
                5 => **guard.as_mut().unwrap() = marker.take(),
                6 => return false,
                7 => return true,
                _ => unreachable!(),
            }
        }
    }
}
