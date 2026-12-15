use exact_android_shell::{HapticCue, HapticInbox, PostInbox};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

pub fn emit() {
    let q = PostInbox::new();
    let wakes = Arc::new(AtomicUsize::new(0));
    let w = wakes.clone();
    println!(
        "pub fn test_ash_post() -> bool:\n\tfacets fuel\n\tvar q: FixedArray[u64, 136]=fixed_new()"
    );
    observe(&q, &wakes, 0, 3, 10, false);
    q.set_wake(Arc::new(move || {
        w.fetch_add(1, Ordering::SeqCst);
    }));
    println!("\tif ash_post(edit q: q.as_mut_slice(), op: 2, arg: 0, stamp: 0, rearm: false)!=0 or q[5]!={}: return false",wakes.load(Ordering::SeqCst));
    observe(&q, &wakes, 0, 5, 20, false);
    let mut batch = Vec::new();
    q.take_batch(&mut batch);
    take(&batch);
    q.finish_batch(vec![], false);
    finish(&q, 0, false, false);
    for (start, n) in [(1000, 128), (2000, 40)] {
        let codes: Vec<_> = (0..n)
            .map(|i| q.try_push(start + i, format!("cmd-{i}").into()) as i32)
            .collect();
        assert!(codes.iter().all(|c| *c == codes[0]));
        println!("\tif not ash_check_fill(edit q: q.as_mut_slice(), n: {n}, at: {start}, code: {}): return false",codes[0]);
        observe(&q, &wakes, 0, 8, 9999, false);
        batch.clear();
        q.take_batch(&mut batch);
        take(&batch);
        observe(&q, &wakes, 0, 13, 9999, false);
        if start == 1000 {
            let tail = batch.split_off(40);
            let before = wakes.load(Ordering::SeqCst);
            q.finish_batch(tail, true);
            finish(&q, 88, true, wakes.load(Ordering::SeqCst) > before);
        } else {
            q.finish_batch(vec![], false);
            finish(&q, 0, false, false);
        }
    }
    observe(&q, &wakes, 0, 65537, 1, false);
    observe(&q, &wakes, 0, 65536, 2, false);
    observe(&q, &wakes, 1, 0, 0, false);
    observe(&q, &wakes, 0, 65537, 3, false);
    observe(&q, &wakes, 0, 0, 3, false);
    println!("\treturn true");
    let inbox = HapticInbox::new();
    let mut result = vec![];
    println!("pub fn test_ash_haptic() -> bool:\n\tfacets fuel\n\tvar h: FixedArray[u32, 98]=fixed_new()\n\tvar c: FixedArray[u32, 96]=fixed_new()");
    for (batch, (n, limit)) in [(42, 64), (0, 0), (31, 2), (12, 0), (8, 32)]
        .into_iter().enumerate() {
        let base = 0x7fc00001 + u32::try_from(batch).unwrap() * 256;
        let burst: Vec<_> = (0..n)
            .map(|i| HapticCue {
                kind: (i % 7) as u8,
                intensity: 0.8,
                sharpness: f32::from_bits(base + i),
            })
            .collect();
        let accepted = inbox.push_batch(&burst);
        println!(
            "\tfor i in 0..<32:\n\t\tc[3*i]=i%7\n\t\tc[3*i+1]={}\n\t\tc[3*i+2]={base}+i",
            0.8f32.to_bits(),
        );
        println!("\tif ash_haptic(edit ring: h.as_mut_slice(), drain: false, limit: {n}, edit cues: c.as_mut_slice())!={accepted}: return false");
        println!("\tfor i in 0..<96:\n\t\tc[i]=0xdeadbeef");
        let drained = inbox.drain_into(&mut result, limit);
        println!("\tif ash_haptic(edit ring: h.as_mut_slice(), drain: true, limit: {limit}, edit cues: c.as_mut_slice())!={drained} or h[1]!={}: return false",inbox.len());
        for (i, v) in result.iter().enumerate() {
            println!(
                "\tif c[{}]!={} or c[{}]!={} or c[{}]!={}: return false",
                3 * i,
                v.kind,
                3 * i + 1,
                v.intensity.to_bits(),
                3 * i + 2,
                v.sharpness.to_bits()
            );
        }
    }
    println!("\treturn true");
}
fn observe(q: &PostInbox, w: &AtomicUsize, op: u32, len: usize, at: u64, rearm: bool) {
    let before = w.load(Ordering::SeqCst);
    let code = if op == 0 {
        q.try_push(at, "x".repeat(len).into()) as i32
    } else {
        q.close();
        0
    };
    let notify = w.load(Ordering::SeqCst) - before;
    println!("\tif ash_post(edit q: q.as_mut_slice(), op: {op}, arg: {len}, stamp: {at}, rearm: {rearm})!={code} or q[5]!={notify} or ash_occupied(q.as_slice())!={}: return false",q.occupied());
}
fn finish(q: &PostInbox, n: usize, rearm: bool, wake: bool) {
    println!("\tif ash_post(edit q: q.as_mut_slice(), op: 4, arg: {n}, stamp: 0, rearm: {rearm})!=0 or q[5]!={} or ash_occupied(q.as_slice())!={}: return false",wake as u8,q.occupied());
}
fn take(batch: &[(u64, Box<str>)]) {
    println!("\tif ash_post(edit q: q.as_mut_slice(), op: 3, arg: 0, stamp: 0, rearm: false)!=0 or q[6]!={}: return false",batch.len());
    let mut begin = 0;
    while begin < batch.len() {
        let mut end = begin + 1;
        while end < batch.len() && batch[end].0 == batch[end - 1].0 + 1 {
            end += 1;
        }
        println!("\tif not ash_check_stamps(q: q.as_slice(), n: {}, begin: {begin}, at: {}): return false",end-begin,batch[begin].0);
        begin = end;
    }
}
