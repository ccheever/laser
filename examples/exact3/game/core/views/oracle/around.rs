use exact_game_core::*;
use std::cell::RefCell;
thread_local! {static LOG: RefCell<Vec<u32>>=const { RefCell::new(Vec::new()) };}
fn log(op: u32, t: Tick) {
    LOG.with(|s| s.borrow_mut().push(op + 16 * t.0 as u32));
}

#[derive(Default, Clone, Copy, Data)]
struct Args {
    paused: bool,
}
struct Clock;
#[derive(Clone)]
struct R;
impl Rig for R {
    fn step(&mut self, _: &Read, at: &RigTick) -> Shot {
        log(8, at.tick);
        Shot::new(
            Camera::new(math::Pose::IDENTITY, Lens::orthographic(1.)),
            false,
            true,
        )
    }
    fn cut(&mut self) {}
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(R)
    }
}
impl Game for Clock {
    type Args = Args;
    fn registration() -> Registration {
        Registration::new().pause("paused")
    }
    fn setup(_: &mut World, _: &Args) {}
    fn tick(w: &mut World, _: &Input, _: &Args) {
        log(4, w.tick())
    }
    fn present(w: &Read, _: &mut Present, _: &Settings) {
        log(6, w.tick())
    }
    fn view(w: &Read, v: &mut ViewTick) {
        log(1, w.tick());
        v.rig(|| R);
    }
}
fn trace(n: u32, stop: u32, pause: u32, hook: u32) {
    let mut s = Sim::new::<Clock>(Args { paused: pause == 0 }, 1, Identity::default()).unwrap();
    s.hold_confirmation();
    let start = s.checkpoint();
    if pause > 0 && pause <= n {
        s.input(InputEvent {
            at: Tick(pause as u64),
            player: Player(0),
            kind: InputKind::Arguments(data::encode(&Args { paused: true })),
        })
        .unwrap();
    }
    let mut v = View::new(
        ViewId(1),
        Size {
            width: 100.,
            height: 100.,
        },
        1.,
    );
    let mut calls = 0;
    let r = s.advance_around(
        &mut [&mut v],
        n as u64,
        &Settings::default(),
        &mut |s, _| log(7, s.tick()),
        &mut |s, after| {
            log(if after { 5 } else { 3 }, s.tick());
            calls += 1;
            if hook == 1 && calls == 2 {
                s.restore(&start).unwrap();
            }
            // 2+k pauses in the before-hook at tick k. The hook
            // succeeds but the admitted step cannot run a game tick.
            if !after && hook >= 2 && s.tick().0 == u64::from(hook-2) {
                s.input(InputEvent {
                    at: s.tick(),
                    player: Player(0),
                    kind: InputKind::Arguments(data::encode(&Args { paused: true })),
                }).unwrap();
                assert!(s.is_paused());
            }
            calls != stop
        },
    );
    let events = LOG.with(|s| s.take());
    print!(
        "around {n} {stop} {pause} {} {} {} {}",
        hook,
        s.tick().0,
        r.scopes_rerun,
        events.len()
    );
    for x in events {
        print!(" {x}");
    }
    println!();
}
pub fn record() {
    for n in [0, 1, 2, 3, 4, 5, 8, 64, 100] {
        trace(n, 0, 999, 0);
        for i in 1..=2 * n.min(5) {
            trace(n, i, 999, 0);
        }
        for p in 0..=n.min(4) {
            trace(n, 0, p, 0);
        }
    }
    for n in [1, 2, 3] {
        trace(n, 0, 999, 1);
    }
    for n in [1, 2, 19] {
        trace(n, 0, 999, 2);
        trace(n, 0, 999, 3);
    }
}
