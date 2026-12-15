use exact_android_shell::{Input, Lifecycle, ShellCrossing, StampedLifecycle, LIFECYCLE_CAPACITY};
use Lifecycle::*;
#[allow(dead_code)]
mod stock {
    include!(concat!(
        env!("RUST_TREE"),
        "/android/shell/src/crossing/lifecycle.rs"
    ));
    pub(super) fn header(q: &LifecycleInbox) -> [u64; 5] {
        [
            q.booked as u64,
            q.overflow as u64,
            q.refused_losses.into(),
            q.pending_loss.into(),
            q.closed.into(),
        ]
    }
}
fn tag(edge: Lifecycle) -> u32 {
    match edge {
        Start => 0,
        Stop => 1,
        Pause => 2,
        Resume => 3,
        Destroy => 4,
        WindowFocus(false) => 5,
        WindowFocus(true) => 6,
        TrimMemory(_) => 7,
        Thermal(_) => 8,
    }
}
pub fn emit() {
    history();
    let choices = [Resume, Pause, WindowFocus(true), WindowFocus(false)];
    println!("pub fn test_ash_focus() -> bool:");
    for a in choices {
        for b in choices {
            for c in choices {
                for d in choices {
                    let order = [a, b, c, d];
                    if !choices.iter().all(|e| order.contains(e)) {
                        continue;
                    }
                    let (main, mut frame) = ShellCrossing::<()>::new().split();
                    let mut expect = 0;
                    let mut packed = 0;
                    for (i, e) in order.into_iter().enumerate() {
                        packed |= tag(e) << (4 * i);
                        assert!(main.lifecycle(e, i as u64, i as u64));
                        for event in frame.drain().inputs {
                            if let Input::Focus { focused, .. } = event {
                                expect |= (1 + focused as u32) << (2 * i);
                            }
                        }
                    }
                    println!("\tif ash_focus_trace(edges: {packed})!={expect}: return false");
                }
            }
        }
    }
    println!("\treturn true");
    let mut q = stock::LifecycleInbox::default();
    println!("pub fn test_ash_lifecycle() -> bool:\n\tvar q: FixedArray[u64, 270]=fixed_new()\n\tvar b: FixedArray[u64, 265]=fixed_new()");
    for (round, loss) in [Pause, WindowFocus(false)].into_iter().enumerate() {
        for i in 0..63 {
            assert_eq!(q.post(TrimMemory(1), i + 3, i + 3), (true, true));
        }
        println!("\tif not ash_fill_lifecycle(edit q: q.as_mut_slice()): return false");
        let mut events = vec![
            loss,
            loss,
            Pause,
            WindowFocus(false),
            Resume,
            WindowFocus(true),
            Thermal(-1),
        ];
        if round == 1 {
            events.extend([Destroy, Start, Destroy])
        }
        for (i, edge) in events.into_iter().enumerate() {
            let wall = 6600 + i as u64;
            let input_ns = 66 + i as u64;
            let (yes, posted) = q.post(edge, wall, input_ns);
            let code = yes as u32 + posted as u32;
            println!("\tif ash_lifecycle(edit q: q.as_mut_slice(), tag: {}, payload: 0, wall: {wall}, input_ns: {input_ns})!={code}: return false",tag(edge));
            for (j, word) in stock::header(&q).iter().enumerate() {
                println!("\tif q[{j}]!={word}: return false");
            }
        }
        let mut items = vec![];
        let refused = q.take(|e| items.push((e.stamp, e.accepted)));
        println!("\tif ash_take_lifecycle(edit q: q.as_mut_slice(), edit batch: b.as_mut_slice())!={refused} or b[0]!={}: return false",items.len());
        assert!(items[..63].iter().enumerate().all(|(i, (s, a))| *a
            && s.edge == TrimMemory(1)
            && s.at_ns == i as u64 + 3
            && s.input_ns == s.at_ns));
        println!("\tif not ash_check_lifecycle(b.as_slice()): return false");
        for (i, (s, a)) in items.iter().enumerate().skip(63) {
            println!(
                "\tif b[{}]!={} or b[{}]!={} or b[{}]!={}: return false",
                4 * i + 1,
                tag(s.edge) + 16 * (*a as u32),
                4 * i + 3,
                s.at_ns,
                4 * i + 4,
                s.input_ns
            );
        }
        let count = items.iter().filter(|x| x.1).count();
        q.delivered(count);
        println!("\tif not ash_delivered(edit q: q.as_mut_slice(), count: {count}): return false");
    }
    println!("\treturn q[0]==0 and q[4]==1");
}

fn history() {
    let mut q = stock::AppliedLifecycle::default();
    println!("pub fn test_ash_history() -> bool:\n\tvar s: FixedArray[u32, 2]=fixed_new()\n\tvar slots: FixedArray[u64, 64]=fixed_new()");
    let mut stamp = 0;
    for (round, (add, take)) in [(5, Some(2)), (3, Some(0)), (1, Some(6)), (2, None)]
        .into_iter()
        .enumerate()
    {
        for _ in 0..add {
            stamp += 1;
            q.push(StampedLifecycle {
                edge: TrimMemory(stamp as i32),
                at_ns: stamp,
                input_ns: stamp * 11,
            });
            println!(
                "\tslots[ash_history(edit state: s.as_mut_slice(), push: true, count: 0)]={stamp}"
            );
        }
        let len = q.len();
        println!("\tif s[1]!={len}: return false");
        for (i, edge) in q.newest_first().enumerate() {
            println!("\tif slots[ash_history_slot(head: s[0], n: s[1], offset: {i}, newest: true)]!={}: return false",edge.at_ns);
        }
        let batch = q.take_prefix(take);
        let n = batch.len();
        println!(
            "\tlet h{round}=ash_history(edit state: s.as_mut_slice(), push: false, count: {n})"
        );
        for (i, edge) in batch.iter().enumerate() {
            println!("\tif slots[ash_history_slot(head: h{round}, n: {n}, offset: {i}, newest: false)]!={}: return false",edge.at_ns);
        }
        println!("\tif s[1]!={}: return false", q.len());
    }
    println!("\treturn true");
}
