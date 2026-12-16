// The listener owns the atomic counter. The slot lock spans one complete
// K transaction, including retries. Only the successful owner moves data.
fn credit(
    counter: &AtomicUsize,
    op: u32,
    amount: usize,
    limit: usize,
    words: &mut [u64; 4],
) -> u32 {
    let (mut last, mut ok, mut observed) = (0, true, 0);
    loop {
        last = crate::tui_abi::ffi::tui_serve_credit(
            op,
            last,
            ok,
            observed,
            amount as u64,
            limit as u64,
            words,
        )
        .unwrap();
        match last {
            1 => observed = counter.load(Ordering::Relaxed) as u64,
            2 => match counter.compare_exchange_weak(
                words[2].try_into().unwrap(),
                words[3].try_into().unwrap(),
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => ok = true,
                Err(actual) => {
                    observed = actual as u64;
                    ok = false;
                }
            },
            3 => {
                counter.fetch_sub(words[2].try_into().unwrap(), Ordering::AcqRel);
            }
            4..=6 => return last,
            _ => unreachable!(),
        }
    }
}

pub(super) struct BudgetGuard {
    counter: Arc<AtomicUsize>,
    words: [u64; 4],
}

impl BudgetGuard {
    pub(super) fn try_reserve(
        counter: &Arc<AtomicUsize>,
        max: usize,
        bytes: usize,
    ) -> Option<Self> {
        let mut words = [0; 4];
        match credit(counter, 0, bytes, max, &mut words) {
            4 => None,
            5 => Some(Self {
                counter: counter.clone(),
                words,
            }),
            _ => unreachable!(),
        }
    }
}

impl Drop for BudgetGuard {
    fn drop(&mut self) {
        assert_eq!(credit(&self.counter, 1, 0, 0, &mut self.words), 5);
    }
}

#[derive(Default)]
struct LatestBinaryState {
    words: [u64; 4],
    payload: Vec<u8>,
}

pub(super) struct LatestBinarySlot {
    state: Mutex<LatestBinaryState>,
    budget: Arc<AtomicUsize>,
    max_budget: usize,
}

impl LatestBinarySlot {
    pub(super) fn new(budget: Arc<AtomicUsize>, max_budget: usize) -> Self {
        Self {
            state: Mutex::default(),
            budget,
            max_budget,
        }
    }

    pub(super) fn put(&self, bytes: Vec<u8>) -> Result<bool, ()> {
        let mut slot = self.state.lock().unwrap();
        match credit(
            &self.budget,
            2,
            bytes.len(),
            self.max_budget,
            &mut slot.words,
        ) {
            4 => Err(()),
            outcome => {
                slot.payload = bytes;
                Ok(outcome == 6)
            }
        }
    }

    pub(super) fn take(&self) -> Option<Vec<u8>> {
        let mut slot = self.state.lock().unwrap();
        match credit(&self.budget, 3, 0, self.max_budget, &mut slot.words) {
            5 => None,
            6 => Some(std::mem::take(&mut slot.payload)),
            _ => unreachable!(),
        }
    }
}

impl Drop for LatestBinarySlot {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.state.lock() {
            assert_eq!(
                credit(&self.budget, 4, 0, self.max_budget, &mut slot.words),
                5
            );
        }
    }
}
