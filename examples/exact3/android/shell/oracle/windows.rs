use exact_android_shell::*;
use std::time::Duration;

pub fn emit() {
    let (main, mut frame) = ShellCrossing::with_bound(Duration::ZERO).split();
    let mut facts = RawViewFacts {
        width_px: 100,
        height_px: 200,
        density: 2.625,
        status: Insets::default(),
        navigation: Insets::default(),
        caption: Insets::default(),
        cutout: Insets::default(),
    };
    let a = main.open_window(1, facts, 100, 100).unwrap();
    let b = main.open_window(2, facts, 110, 110).unwrap();
    let stale = main.update_facts(&a, facts);
    let batch = frame.drain();
    let attached = batch.window.unwrap();
    println!("pub fn test_ash_windows() -> bool:\n\tvar s: FixedArray[u64, 34]=fixed_new()\n\tvar h: FixedArray[u64, 7]=fixed_new()");
    println!("\tif ash_full(edit s: s.as_mut_slice()): return false");
    for (i, wall) in [(1, 100), (2, 110)] {
        println!("\tif ash_entry(edit s: s.as_mut_slice(), staged: false)!={i}: return false");
        println!("\tif not ash_publish(edit s: s.as_mut_slice(), slot: {i}, staged: false, wall: {wall}): return false");
    }
    println!(
        "\tif (ash_update(edit s: s.as_mut_slice(), id: 1, same: true)!=0)!={stale}: return false"
    );
    println!("\tif not ash_drain(edit s: s.as_mut_slice(), all: true, edit handoff: h.as_mut_slice()): return false");
    println!(
        "\tif h[0]!={} or h[1]!={} or h[2]!=1 or h[3]!=1: return false",
        attached.owner(),
        batch.facts.unwrap().0.eq(&b) as u32 + 1
    );
    assert_eq!(main.surface_destroyed(&a, 120), WaitOutcome::Completed);
    println!("\tif ash_complete(edit s: s.as_mut_slice(), id: 1)!=1: return false");
    for width in [100, 201, 201] {
        facts.width_px = width;
        let ok = main.update_facts(&b, facts);
        let changed = frame.drain().facts.is_some();
        println!(
            "\tif ash_update(edit s: s.as_mut_slice(), id: 2, same: {})!={}: return false",
            !changed,
            ok as u8 + changed as u8
        );
        println!("\tif ash_drain(edit s: s.as_mut_slice(), all: true, edit handoff: h.as_mut_slice())!={changed}: return false");
    }
    let c = main.open_window(3, facts, 130, 130).unwrap();
    println!("\tif ash_entry(edit s: s.as_mut_slice(), staged: false)!=1 or s[0]!=3: return false");
    println!("\tif not ash_publish(edit s: s.as_mut_slice(), slot: 1, staged: false, wall: 130): return false");
    println!(
        "\tif s[19]!={} or s[15]!=2: return false",
        attached.end_requested_at_ns().unwrap()
    );
    println!("\tif ash_work(s.as_slice())!=5: return false");
    assert_eq!(main.surface_destroyed(&c, 140), WaitOutcome::TimedOut);
    println!("\ts[22]=1\n\ts[26]=140\n\tif ash_work(s.as_slice())!=7: return false");
    let end = frame.drain();
    println!("\tif not ash_drain(edit s: s.as_mut_slice(), all: true, edit handoff: h.as_mut_slice()): return false");
    println!(
        "\treturn h[0]=={} and h[1]=={} and h[2]==1 and h[3]==1",
        end.window.is_some() as u8,
        end.facts.is_some() as u8
    );
    println!("pub fn test_ash_deadlines() -> bool:");
    println!(
        "\tif ash_order(left: 17, a: 1, right: 17, b: 2)!={}: return false",
        a.cmp(&b) as i8
    );
    for charged in [false, true] {
        let prior = main.window_timeouts();
        assert_eq!(main.surface_destroyed(&b, 150), WaitOutcome::TimedOut);
        let result = if main.window_timeouts() == prior {
            5
        } else {
            4
        };
        println!("\tif ash_wait(local: true, registered: true, completed: false, expired: true, on_time: false, charged: {charged})!={result}: return false");
    }
    drop(attached);
    assert_eq!(main.surface_destroyed(&b, 160), WaitOutcome::Completed);
    println!("\treturn ash_wait(local: true, registered: true, completed: true, expired: false, on_time: true, charged: true)==3");
}
