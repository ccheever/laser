// The probe inserts the pinned QueuedInput and PostedOrder declarations,
// and the production queue adapter with selectable omitted calls.
use exact_engine_api::*;
use std::collections::VecDeque;
mod ce_bindings { include!("abi/combined.rs"); }

fn sample(n: u64) -> QueuedInput {
    let ms = n as f64 + 0.125;
    let mut epoch = reply_authority::ReplyEpoch::default();
    let stamp = epoch.issue_for_owner(3, 5, n).1;
    let arm = ArmedDeadline {
        time: Deadline { at_ms: ms, now_ms: 0., tolerance_ms: 1.5 },
        owner: n,
        construction: Construction { session: 3, generation: 1, stamp },
    };
    QueuedInput {
        event: Event::DismissModal { modal_root_visit: n },
        arrival_ms: (n % 3 != 0).then_some(ms),
        secure: n & 2 != 0,
        captured: n & 1 != 0,
        wake: (n % 4 == 0).then_some((arm, ms)),
        arrival: (n % 3 != 1).then(|| Arrival::try_from(ms).unwrap()),
        order: match n % 4 {
            0 => clock_arm::PostedOrder::Arrival,
            1 => clock_arm::PostedOrder::Worker(ms),
            2 => clock_arm::PostedOrder::Untimed,
            _ => clock_arm::PostedOrder::Replay,
        },
    }
}

fn main() {
    let mut actual = InputQueue::new();
    let mut expected = VecDeque::new();
    assert!(actual.is_empty());
    let mut n = 0;
    for chunk in 0..128 {
        while expected.len() < QUEUE_BOUND {
            n += 1;
            let item = sample(n);
            expected.push_back(QueuedInput { event: item.event.clone(), ..item });
            actual.push_back(item);
        }
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual.front().unwrap().event, expected[0].event);
        for (i, entry) in actual.iter().enumerate() {
            assert_eq!(entry.event, expected[i].event);
        }
        for _ in 0..=chunk % QUEUE_BOUND {
            let item = actual.pop_front().unwrap();
            let wanted = expected.pop_front().unwrap();
            assert_eq!(item.event, wanted.event);
            assert_eq!(item.wake, wanted.wake);
            assert_eq!(item.arrival, wanted.arrival);
            assert_eq!(item.arrival_ms, wanted.arrival_ms);
            assert_eq!(item.secure, wanted.secure);
            assert_eq!(item.captured, wanted.captured);
            assert!(item.order == wanted.order);
        }
        let drained: Vec<_> = actual.drain(..).collect();
        assert!(actual.is_empty());
        assert_eq!(drained.len(), expected.len());
        actual.extend(drained);
    }
    assert!(actual.pop_front().is_none());
    println!("{n}");
}
