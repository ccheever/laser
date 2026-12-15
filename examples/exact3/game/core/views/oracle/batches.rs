// Both routing modules in the suite run exactly the same game.
use exact_game_core::{Sim, View};
fn snapshot(s: &Sim, v: &View) {
    let pair = v.camera();
    let x = |c: &exact_game_core::Camera| c.pose.translation.x.to_bits();
    print!(
        " {} {} {} {}",
        s.tick().0,
        pair.map(|p| x(p.0)).unwrap_or(u32::MAX),
        pair.and_then(|p| p.1).map(x).unwrap_or(u32::MAX),
        v.rig_moving() as u32
    );
}

mod rig {
    include!(concat!(env!("RUST_TREE"), "/game/core/tests/rig/rig.rs"));
    use super::{snapshot, TAPED};
    pub fn record() {
        for rig in [false, true] {
            for hand in [false, true] {
                for batch in [1, 8] {
                    let (mut s, mut v) = scene(Mode {
                        rig,
                        hand,
                        cut: false,
                    });
                    print!(
                        "batch {} {} {batch} 8 0 1 0",
                        TAPED as u32,
                        rig as u32 + 2 * hand as u32
                    );
                    advance(&mut s, &mut v, 0);
                    snapshot(&s, &v);
                    for _ in 0..8 / batch {
                        advance(&mut s, &mut v, batch);
                        snapshot(&s, &v);
                    }
                    if hand && rig {
                        s.edit(|w| w.resource_mut::<Mode>().hand = false);
                        advance(&mut s, &mut v, 1);
                    } else {
                        s.view(&mut v, &Settings::default());
                    }
                    snapshot(&s, &v);
                    println!();
                }
            }
        }
        let (mut s, mut v) = scene(Mode {
            rig: true,
            ..Mode::default()
        });
        advance(&mut s, &mut v, 0);
        print!("batch {} 1 8 8 0 1 1", TAPED as u32);
        snapshot(&s, &v);
        run_advance(&mut s, &mut [&mut v], 8, &mut |_, _| {});
        snapshot(&s, &v);
        s.view(&mut v, &Settings::default());
        snapshot(&s, &v);
        println!();

        let (mut s, mut v) = scene(Mode {
            rig: true,
            ..Mode::default()
        });
        s.hold_confirmation();
        print!("rollback {}", TAPED as u32);
        for n in [0, 100] {
            advance(&mut s, &mut v, n);
            snapshot(&s, &v);
        }
        let cp = s.checkpoint();
        let k = v.keep();
        advance(&mut s, &mut v, 8);
        snapshot(&s, &v);
        s.restore(&cp).unwrap();
        v.put_back(&s, k.clone()).unwrap();
        s.view(&mut v, &Settings::default());
        snapshot(&s, &v);
        advance(&mut s, &mut v, 8);
        snapshot(&s, &v);
        s = Sim::load::<Scene>(&s.save()).unwrap();
        advance(&mut s, &mut v, 0);
        snapshot(&s, &v);
        println!();
    }
}

mod fixes {
    include!(concat!(env!("TMPDIR"), "/observations.rs"));
    include!(concat!(
        env!("RUST_TREE"),
        "/game/core/tests/rig/rig_fixes.rs"
    ));
    use super::{snapshot, TAPED};
    pub fn record() {
        for kind in 0..3 {
            trace_wrong_keep(|_| {}, kind);
        }
        for mode in 0..5 {
            trace_future_configuration(|_| {}, mode);
        }
        trace_abandoned_branch_transfer(|_| {});
        trace_immediate_restore(|_| {});
        trace_restore_cut(|_| {});
        trace_restoring_an_edit_of_an_abandoned_line_cuts();
        for (total, pause) in [(8, 0), (64, 0), (8, 3)] {
            for batch in [1, total] {
                let (mut s, mut v) = scene(true, false);
                if pause != 0 {
                    s.input(InputEvent {
                        at: Tick(pause),
                        player: Player(0),
                        kind: InputKind::Arguments(data::encode(&Control {
                            paused: true,
                            ..Control::default()
                        })),
                    })
                    .unwrap();
                }
                print!("batch {} 1 {batch} {total} {pause} 0 0", TAPED as u32);
                for _ in 0..total / batch {
                    advance(&mut s, &mut v, batch);
                    snapshot(&s, &v);
                }
                s.view(&mut v, &Settings::default());
                snapshot(&s, &v);
                println!();
            }
        }
        for switch in [false, true] {
            let (mut s, mut v) = scene(false, true);
            print!("install {} {}", TAPED as u32, switch as u32);
            advance(&mut s, &mut v, 2);
            snapshot(&s, &v);
            if switch {
                s.edit(|w| {
                    let mut c = w.resource_mut::<Control>();
                    c.rig = true;
                    c.hand = false;
                });
            } else {
                for _ in 0..2 {
                    s.view(&mut v, &Settings::default());
                    snapshot(&s, &v);
                }
            }
            advance(&mut s, &mut v, 1);
            snapshot(&s, &v);
            println!();
        }
    }
}
