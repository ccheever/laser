use crate::k;

#[derive(Clone, Copy)]
struct Clock {
    since: Instant,
    state: [u64; 21],
}
thread_local! {
    static CLOCK: Cell<Option<Clock>> = const { Cell::new(None) };
}

pub fn start() {
    let mut clock = CLOCK.get().unwrap_or_else(|| Clock {
        since: Instant::now(),
        state: [0; 21],
    });
    let fresh = k::sw_clock_begin(&mut clock.state).unwrap();
    clock.since = Instant::now();
    CLOCK.set(Some(clock));
    assert!(fresh);
}
pub fn finish() -> Reading {
    let mut clock = CLOCK.take().expect("start the read profile first");
    let elapsed = clock.since.elapsed().as_nanos() as u64;
    assert_ne!(
        k::sw_clock_move(&mut clock.state, 0, elapsed, false).unwrap(),
        0
    );
    Reading {
        nanos: clock.state[..9].try_into().unwrap(),
        spans: clock.state[9..18].try_into().unwrap(),
        runs: clock.state[18],
        merged_runs: clock.state[19],
    }
}
fn switch(next: u32, count: bool) -> u32 {
    let Some(mut clock) = CLOCK.get() else {
        return 0;
    };
    let now = Instant::now();
    let elapsed = (now - clock.since).as_nanos() as u64;
    let previous = k::sw_clock_move(&mut clock.state, next, elapsed, count).unwrap();
    clock.since = now;
    CLOCK.set(Some(clock));
    previous
}
pub(crate) struct Span(u32);
impl Drop for Span {
    fn drop(&mut self) {
        if self.0 != 0 {
            switch(self.0, false);
        }
    }
}
pub(crate) fn span(part: Part) -> Span {
    Span(switch(part as u32 + 1, true))
}
fn profile_run(merged: bool) {
    if let Some(mut clock) = CLOCK.get() {
        assert!(k::sw_clock_run(&mut clock.state, merged).unwrap());
        CLOCK.set(Some(clock));
    }
}
pub(crate) fn run() {
    profile_run(false)
}
pub(crate) fn merged_run() {
    profile_run(true)
}
