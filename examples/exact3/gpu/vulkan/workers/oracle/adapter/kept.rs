use crate::{
    presentation_mode::{Untracked, Warmth},
    thread_join::ThreadJoin,
};
#[cfg(any(target_os = "android", feature = "frame-pacing", test))]
use std::sync::atomic::AtomicUsize;
#[cfg(test)]
use std::sync::atomic::Ordering;
use std::{
    marker::PhantomData,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, Condvar, Mutex},
    time::Instant,
};
pub(crate) type Task = Box<dyn FnOnce() + Send>;
pub(crate) const MOST: usize = 7;

#[derive(Default)]
struct Loan {
    q: [u64; 14],
    // The host retains the callable objects. Only K can issue a live ticket.
    slots: Vec<Option<Task>>,
}
#[derive(Default)]
struct Shared {
    loan: Mutex<Loan>,
    work: Condvar,
    ended: Condvar,
    #[cfg(test)]
    tally: Arc<Tally>,
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct Tally {
    pub made: std::sync::atomic::AtomicU64,
    pub returned: std::sync::atomic::AtomicU64,
    pub joined: std::sync::atomic::AtomicU64,
    pub given: std::sync::atomic::AtomicU64,
    pub woken: std::sync::atomic::AtomicU64,
}
#[cfg(test)]
impl Tally {
    pub fn read(&self) -> [u64; 3] {
        [&self.made, &self.returned, &self.joined].map(|v| v.load(Ordering::Acquire))
    }
}
impl Shared {
    fn step(&self, loan: &mut Loan, op: u32, n: u64) -> u64 {
        let result = worker_bridge::gv_workers_step(&mut loan.q, op, n).unwrap();
        assert_ne!(result, u64::MAX, "invalid worker step {op}");
        #[cfg(test)]
        {
            let t = &self.tally;
            for (counter, &v) in [&t.given, &t.woken, &t.made, &t.returned, &t.joined]
                .into_iter()
                .zip(&loan.q[8..13])
            {
                counter.store(v, Ordering::Release);
            }
        }
        result
    }
    fn command(&self, op: u32, n: u64) -> u64 {
        self.step(&mut self.loan.lock().unwrap(), op, n)
    }
    fn take(&self, op: u32) -> Option<Task> {
        let mut loan = self.loan.lock().unwrap();
        loop {
            match self.step(&mut loan, op, 0) {
                0 => return None,
                1 => {
                    loan = if op == 6 {
                        self.work.wait(loan).unwrap()
                    } else {
                        self.ended.wait(loan).unwrap()
                    }
                }
                id => return Some(loan.slots[(id - 2) as usize].take().unwrap()),
            }
        }
    }
}
fn run(task: Task) {
    let _ = catch_unwind(AssertUnwindSafe(task));
}

#[derive(Default)]
pub(crate) struct Kept<W: Warmth = Untracked> {
    shared: Arc<Shared>,
    threads: Vec<ThreadJoin>,
    marker: PhantomData<W>,
}
#[cfg(any(target_os = "android", feature = "frame-pacing", test))]
impl Kept<AtomicUsize> {
    pub fn warming(&self) -> bool {
        self.shared.command(14, 0) != 0
    }
}
impl<W: Warmth> Kept<W> {
    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.shared.command(15, 0) as usize
    }
    pub fn grow(
        &mut self,
        wanted: usize,
        mut warm: impl FnMut() -> Option<Task>,
        mut allowed: impl FnMut() -> std::io::Result<()>,
    ) {
        loop {
            match self.shared.command(1, wanted as u64) {
                0 => return,
                2 => {
                    if !matches!(self.end_by(Some(Instant::now())), Ok(true)) {
                        return;
                    }
                    continue;
                }
                1 => {}
                _ => unreachable!(),
            }
            let shared = self.shared.clone();
            let task = warm();
            let tracked = W::TRACKED && task.is_some();
            shared.command(2, tracked as u64);
            let start = allowed();
            #[cfg(test)]
            if start.is_err() {
                crate::trace::injected();
            }
            let result = start.and_then(|()| {
                std::thread::Builder::new()
                    .name("exact-gpu-pipeline".into())
                    .spawn(move || {
                        if let Some(task) = task {
                            run(task);
                            if tracked {
                                shared.command(13, 0);
                            }
                        }
                        while let Some(task) = shared.take(6) {
                            run(task);
                            shared.command(7, 0);
                            shared.ended.notify_all();
                        }
                    })
            });
            match result {
                Ok(handle) => {
                    self.threads.push(ThreadJoin::new(handle));
                    self.shared.command(3, 0);
                }
                Err(_) => {
                    self.shared.command(4, 0);
                    return;
                }
            }
        }
    }
    fn give(&mut self, tasks: &mut impl ExactSizeIterator<Item = Task>) -> bool {
        let mut loan = self.shared.loan.lock().unwrap();
        match self.shared.step(&mut loan, 5, tasks.len() as u64) {
            0 => false,
            1 => {
                drop(loan);
                let _ = self.end_by(Some(Instant::now() + crate::present::BOUND));
                false
            }
            ticket => {
                if ticket == 2 {
                    loan.slots.clear();
                }
                assert_eq!(ticket - 2, loan.slots.len() as u64);
                loan.slots.extend(tasks.map(Some));
                drop(loan);
                self.shared.work.notify_all();
                true
            }
        }
    }
    pub fn run(&mut self, tasks: Vec<Task>) {
        if self.shared.command(17, tasks.len() as u64) == 0 {
            return;
        }
        let mut tasks = tasks.into_iter();
        let first = tasks.next().unwrap();
        let given = self.give(&mut tasks);
        run(first);
        tasks.for_each(run);
        if given {
            while let Some(task) = self.shared.take(8) {
                run(task);
            }
        }
    }
    pub fn end(&mut self) {
        let _ = self.end_by(None);
    }
    pub fn end_by(&mut self, until: Option<Instant>) -> std::io::Result<bool> {
        let slots = {
            let mut loan = self.shared.loan.lock().unwrap();
            self.shared.step(&mut loan, 9, 0);
            std::mem::take(&mut loan.slots)
        };
        drop(slots);
        self.shared.work.notify_all();
        loop {
            let count = self.shared.command(10, 0) as usize;
            if count == 0 {
                return Ok(true);
            }
            if self.threads[count - 1].collect(until, None)?.is_none() {
                return Ok(false);
            }
            self.threads.pop();
            self.shared.command(11, 0);
        }
    }
    pub fn whole(&mut self) {
        if self.shared.command(12, 0) != 0 {
            let _ = self.end_by(Some(Instant::now() + crate::present::BOUND));
        }
    }
    #[cfg(test)]
    pub fn leave(&mut self, tasks: Vec<Task>) {
        assert!(
            self.give(&mut tasks.into_iter()),
            "no kept thread to leave a task with"
        );
    }
    #[cfg(test)]
    pub fn wait_for_closure(&self) -> impl FnOnce() + Send + use<W> {
        let shared = self.shared.clone();
        move || {
            let guard = shared.loan.lock().unwrap();
            drop(
                shared
                    .work
                    .wait_while(guard, |q| shared.step(q, 16, 0) == 0)
                    .unwrap(),
            );
        }
    }
    #[cfg(test)]
    pub fn tally(&self) -> Arc<Tally> {
        self.shared.tally.clone()
    }
    #[cfg(all(test, feature = "surface-tests"))]
    pub fn refuse_join_spawn(&mut self) {
        self.threads.last_mut().unwrap().refuse_spawn();
    }
}
impl<W: Warmth> Drop for Kept<W> {
    fn drop(&mut self) {
        self.end();
    }
}

#[cfg(test)]
#[path = "../tests/support/kept_tests.rs"]
mod tests;
