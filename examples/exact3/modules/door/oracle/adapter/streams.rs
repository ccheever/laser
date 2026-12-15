use crate::store::Store;

#[derive(Clone, Debug)]
pub struct LatestValueStream<T> {
    k: Store,
    payload: Option<T>,
}
impl<T: Clone> LatestValueStream<T> {
    pub fn new(mode: HostClockMode, window_ms: u32) -> Self {
        let k = Store::default();
        k.call(20, &[mode as u64, window_ms.into()]);
        Self { k, payload: None }
    }
    pub fn push(&mut self, now: u64, value: T) {
        self.k.call(21, &[now, 1]);
        if self.k.get(1, 2) != 0 {
            self.payload = Some(value)
        }
    }
    pub fn armed_deadline_ms(&self) -> Option<u64> {
        (self.k.get(1, 4) != 0).then(|| self.k.get(1, 3))
    }
    fn take(&mut self, op: u32, now: u64) -> Option<T> {
        if self.k.call(op, &[now]) == 0 {
            None
        } else {
            self.payload.take()
        }
    }
    pub fn on_display_frame(&mut self) -> Option<T> {
        self.take(23, 0)
    }
    pub fn on_clock(&mut self, now_ms: u64) -> Option<T> {
        self.take(22, now_ms)
    }
    pub fn end(&mut self) {
        self.take(24, 0);
    }
    pub fn is_ended(&self) -> bool {
        self.k.get(1, 5) != 0
    }
}

#[derive(Debug)]
struct Payloads<T> {
    k: Store,
    items: Vec<Option<T>>,
    error: Option<DoorError>,
}
impl<T: Clone> Payloads<T> {
    fn new(lossy: bool, capacity: u32) -> Self {
        let k = Store::default();
        k.call(30, &[lossy as u64, capacity.into()]);
        Self {
            k,
            items: vec![None],
            error: None,
        }
    }
    fn push(&mut self, value: T) -> u64 {
        let result = self.k.call(31, &[]);
        self.items[self.k.answer(0) as usize].take();
        match self.k.get(1, 6) {
            0 => {
                let slot = self.k.answer(2) as usize;
                if slot == self.items.len() {
                    self.items.push(None);
                }
                self.items[slot] = Some(value);
            }
            2 => {
                self.error = Some(DoorError::OverflowError {
                    capacity: usize::try_from(self.k.get(1, 1)).unwrap(),
                })
            }
            _ => (),
        }
        result
    }
    fn offered(&self, max: usize) -> Vec<LossTolerantRecord<T>> {
        let k = &self.k;
        (0..k.call(32, &[max as u64]))
            .map(|i| match k.call(33, &[max as u64, i]) {
                1 => LossTolerantRecord::Item {
                    value: self.items[k.answer(0) as usize].as_ref().unwrap().clone(),
                    producer_seq: k.answer(1),
                    delivery_seq: k.answer(2),
                },
                2 => LossTolerantRecord::Gap {
                    dropped_count: k.answer(0),
                    delivery_seq: k.answer(1),
                    first_lost_seq: k.answer(2),
                    last_lost_seq: k.answer(3),
                },
                _ => unreachable!(),
            })
            .collect()
    }
    fn finish(&mut self, n: usize, result: Result<(), StreamRefusal>) -> Result<usize, DoorError> {
        let status = match result {
            Ok(()) => 0,
            Err(StreamRefusal::DoorSuspended) => 1,
            Err(StreamRefusal::CommitRefused(_)) => 2,
        };
        let cause = match &result {
            Err(StreamRefusal::CommitRefused(s)) => self.k.name(s),
            _ => 0,
        };
        let used = self.k.call(34, &[n as u64, status, cause]);
        let drops = self.k.answer(0);
        let refused = self.k.answer(1) != 0;
        for i in 0..drops {
            self.items[self.k.call(38, &[i]) as usize].take();
        }
        if refused {
            let error = DoorError::CommitRefused {
                cause: self.k.text(self.k.get(1, 7)),
            };
            self.error = Some(error.clone());
            return Err(error);
        }
        Ok(usize::try_from(used).unwrap())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LosslessStream<T>(Payloads<T>);
impl<T: Clone> LosslessStream<T> {
    pub fn new(capacity: u32) -> Self {
        Self(Payloads::new(false, capacity))
    }
    pub fn push(&mut self, item: T) -> Result<(), DoorError> {
        match self.0.push(item) {
            0 | 1 => Ok(()),
            2 | 3 => Err(self.0.error.as_ref().unwrap().clone()),
            _ => unreachable!(),
        }
    }
    pub fn drain_batch<F: FnMut(&[T]) -> Result<(), StreamRefusal>>(
        &mut self,
        max: usize,
        mut deliver: F,
    ) -> Result<usize, DoorError> {
        let k = &self.0.k;
        let batch: Vec<T> = (0..k.call(32, &[max as u64]))
            .map(|i| {
                assert_eq!(k.call(33, &[max as u64, i]), 1);
                self.0.items[k.answer(0) as usize].as_ref().unwrap().clone()
            })
            .collect();
        if batch.is_empty() {
            return self.terminal_error().cloned().map_or(Ok(0), Err);
        }
        self.0.finish(batch.len(), deliver(&batch))
    }
    pub fn end_clean(&mut self) {
        self.0.k.call(35, &[]);
    }
    pub fn pending_len(&self) -> usize {
        usize::try_from(self.0.k.get(2, 1)).unwrap()
    }
    pub fn terminal_error(&self) -> Option<&DoorError> {
        (self.0.k.get(1, 6) >= 2).then(|| self.0.error.as_ref().unwrap())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LossTolerantStream<T>(Payloads<T>);
impl<T: Clone> LossTolerantStream<T> {
    pub fn new(capacity: u32) -> Self {
        Self(Payloads::new(true, capacity))
    }
    pub fn push(&mut self, value: T) -> u64 {
        self.0.push(value)
    }
    pub fn drain_batch<F: FnMut(&[LossTolerantRecord<T>]) -> Result<(), StreamRefusal>>(
        &mut self,
        max: usize,
        mut deliver: F,
    ) -> Result<usize, DoorError> {
        let batch = self.0.offered(max);
        if batch.is_empty() {
            return Ok(0);
        }
        self.0.finish(batch.len(), deliver(&batch))
    }
    pub fn end(&mut self) {
        self.0.k.call(35, &[]);
    }
    pub fn has_pending_gap(&self) -> bool {
        self.0.k.call(36, &[]) != 0
    }
}

// The host can only borrow, clone or drop an opaque T. Use K's
// logical order for these calls, even when the ring has wrapped.
impl<T: Clone> Clone for Payloads<T> {
    fn clone(&self) -> Self {
        let mut items = vec![None; self.items.len()];
        for i in 0..self.k.get(2, 1) {
            let slot = self.k.call(37, &[i]) as usize;
            items[slot] = self.items[slot].clone();
        }
        Self {
            k: self.k.clone(),
            items,
            error: self.error.clone(),
        }
    }
}
impl<T> Drop for Payloads<T> {
    fn drop(&mut self) {
        if self.items.len() > 1 && std::mem::needs_drop::<T>() {
            for i in 0..self.k.get(2, 1) {
                self.items[self.k.call(37, &[i]) as usize].take();
            }
        }
    }
}

fn compare(a: &Store, b: &Store, len: u64) -> u64 {
    a.call(
        39,
        &[
            b.get(1, 0),
            b.get(1, 1),
            b.get(1, 2),
            b.get(1, 3),
            b.get(1, 4),
            b.get(1, 5),
            b.get(1, 6),
            len,
        ],
    )
}
impl<T: PartialEq> PartialEq for LatestValueStream<T> {
    fn eq(&self, other: &Self) -> bool {
        compare(&self.k, &other.k, 0) == 1 && self.payload == other.payload
    }
}
impl<T: Eq> Eq for LatestValueStream<T> {}

impl<T: PartialEq> PartialEq for Payloads<T> {
    fn eq(&self, other: &Self) -> bool {
        let a = &self.k;
        let b = &other.k;
        match compare(a, b, b.get(2, 1)) {
            0 => return false,
            2 if self.error != other.error => return false,
            _ => (),
        }
        (0..a.get(2, 1)).all(|i| {
            let x = a.call(37, &[i]) as usize;
            let y = b.call(37, &[i]) as usize;
            a.answer(1) == b.answer(1) && self.items[x] == other.items[y]
        })
    }
}
impl<T: Eq> Eq for Payloads<T> {}
