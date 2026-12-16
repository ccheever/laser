use std::io::Write;
// The three held flights in fill_slots, then the same completion prefix
// once the driver's hold lifts or a completion query fails.
pub(super) fn slots(root: &super::Driver, status: u64) {
    let mut queue = Queue {
        completed: 1,
        ..Default::default()
    };
    let mut input = [1, 0, 3, 99, 99, 99, 99, 99, 2, status, 3, 1, 4, 1];
    for pair in input[8..].chunks_exact_mut(2) {
        queue.flight.push_back(Flight { serial: pair[0] });
        queue.cx.status.insert(pair[0], pair[1]);
    }
    let result = queue.reap();
    let mut expected = input;
    expected[0] = queue.completed;
    expected[3] = queue.cx.calls.get();
    expected[4] = 3 - queue.flight.len() as u64;
    expected[5] = queue.counters.0;
    expected[6] = queue.passes.0;
    expected[7] = result.err().unwrap_or_default().as_raw() as u32 as u64;
    compare_walk!(root, gv_queue_reap, input, expected, result.is_err() as u32);
}

pub(super) fn faults(root: &super::Driver) {
    for through in [0, 1, 2, 3, u64::MAX] {
        let mut queue = Queue::default();
        let input = [through, 99, 1, 2, 2, 3];
        for (i, &serial) in input[2..].iter().enumerate() {
            queue.faults.push_back((serial, i as u64, 0));
        }
        queue.publish_faults(through);
        let mut expected = input;
        expected[1] = queue.replies.len() as u64;
        let got = compare_walk!(root, gv_queue_faults, input, expected, 0);
        assert!(queue.replies.into_iter().eq(0..got[1]));
    }
}
