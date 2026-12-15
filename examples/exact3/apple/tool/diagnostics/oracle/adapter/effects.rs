// One effect is executed between a request and its matching completion.
// The inner request cells always come from K.
#[doc(hidden)]
pub struct DiagEffects {
    task: u32,
    job: [u64; 17],
}
impl DiagEffects {
    pub fn open(task: u32, count: u64) -> Self {
        let mut job = [0; 17];
        job[0] = 1;
        job[7] = count;
        assert_eq!(diag_k::at_effect_step(task, &mut job, &[]).unwrap(), 0);
        assert_ne!(job[3], 0);
        Self { task, job }
    }
    pub fn op(&self) -> u64 {
        self.job[3]
    }
    pub fn handle(&self) -> u64 {
        self.job[12]
    }
    pub fn index(&self) -> usize {
        self.job[13] as usize
    }
    pub fn error(&self) -> u64 {
        self.job[4]
    }
    pub fn complete(&mut self, result: u64, error: u64, count: u64) {
        let mut done = [0; 8];
        done[..4].copy_from_slice(&self.job[9..13]);
        done[4] = result;
        done[5] = error;
        done[7] = count;
        assert_eq!(
            diag_k::at_effect_step(self.task, &mut self.job, &done).unwrap(),
            0
        );
    }
    pub fn once<T>(task: u32, op: u64, host: impl FnOnce() -> T) -> T {
        let mut job = Self::open(task, 0);
        assert_eq!(job.op(), op);
        let value = host();
        job.complete(0, 0, 0);
        assert_eq!(job.job[8], 1);
        value
    }
}
