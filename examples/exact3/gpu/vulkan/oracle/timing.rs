use super::*;
use std::num::NonZeroU32;
type Event = (u32, u32, u64, u64);

fn apply(q: &mut timing::TimingQueue, (op, tag, id, at): Event) -> (u32, Vec<u64>) {
    let single = |n: Option<u64>| (n.is_some() as u32, n.into_iter().collect());
    match op {
        1 => single(Some(q.tag().get() as u64)),
        2 => single(Some(q.latest_tag().get() as u64)),
        3 => single(Some(q.exhausted() as u64)),
        4 => single(
            q.push(NonZeroU32::new(tag).unwrap(), SubmissionId(id), at)
                .map(|v| v.0),
        ),
        5 => single(q.expires(SubmissionId(id), at)),
        6 => single(q.earliest_expiry()),
        7 => {
            let mut answers = vec![];
            q.expire(at, |id, result| {
                assert_eq!(result, Presentation::NotReported);
                answers.push(id.0);
            });
            (1, answers)
        }
        8 => match q.reported(&vk::PastPresentationTimingGOOGLE {
            present_id: tag,
            actual_present_time: at,
            ..Default::default()
        }) {
            Some((id, Presentation::NotReported)) => single(Some(id.0)),
            Some((id, Presentation::Presented { at })) => (2, vec![id.0, at]),
            None => single(None),
            _ => unreachable!(),
        },
        9 => (1, q.drain().map(|v| v.0).collect()),
        10 => single(Some(q.len() as u64)),
        11 => single(Some(q.is_empty() as u64)),
        _ => unreachable!(),
    }
}

fn trace(out: &mut impl Write, name: &str, events: &[Event]) {
    writeln!(out, "trace {name}").unwrap();
    for (i, &(op, tag, id, at)) in events.iter().enumerate() {
        // Recreate the prefix, so draining to observe order leaves the next event unchanged.
        let mut q = timing::TimingQueue::default();
        for event in &events[..i] {
            apply(&mut q, *event);
        }
        let (status, answers) = apply(&mut q, events[i]);
        let min = q.earliest_expiry();
        let ids: Vec<_> = q.drain().map(|v| v.0).collect();
        write!(
            out,
            "time {op} {tag} {id} {at} {status} {} {} {} {}",
            answers.len(),
            ids.len(),
            min.is_some() as u8,
            min.unwrap_or(0)
        )
        .unwrap();
        for x in answers.iter().chain(&ids) {
            write!(out, " {x}").unwrap();
        }
        writeln!(out).unwrap();
    }
}

pub fn harvest(out: &mut impl Write) {
    // Both success cases and their deliberately broken variants in timing_queue.rs.
    let mut bounded = vec![];
    for i in 1..=11 {
        bounded.extend([(1, 0, 0, 0), (4, i, i as u64, 0)]);
    }
    trace(out, "bounded", &bounded);
    trace(
        out,
        "unknown",
        &[
            (1, 0, 0, 0),
            (4, 1, 1, 0),
            (1, 0, 0, 0),
            (4, 2, 2, 0),
            (8, 1, 0, 0),
            (8, 2, 0, 17),
            (11, 0, 0, 0),
        ],
    );
    let max = u64::MAX;
    let wait = 2_000_000_000;
    trace(
        out,
        "boundaries",
        &[
            (6, 0, 0, 0),
            (3, 0, 0, 0),
            (11, 0, 0, 0),
            (10, 0, 0, 0),
            (9, 0, 0, 0),
            (7, 0, 0, max),
            (1, 0, 0, 0),
            (2, 0, 0, 0),
            (4, 1, max, 13),
            (4, 2, 0, 20),
            (4, 3, max, 31),
            (5, 0, 0, 1),
            (5, 0, max, 8),
            (5, 0, 1, 2),
            (6, 0, 0, 0),
            (7, 0, 0, wait),
            (7, 0, 0, wait + 1),
            (7, 0, 0, wait + 7),
            (8, 2, 0, 5),
            (7, 0, 0, wait + 8),
            (8, 3, 0, max),
            (8, 0, 0, 1),
            (4, 1, 0, max - wait),
            (4, 2, 1, max - wait + 1),
            (4, 3, 2, max - wait - 1),
            (6, 0, 0, 0),
            (7, 0, 0, max - 1),
            (7, 0, 0, max),
            (4, 1, 0, 0),
            (4, 2, 1, 1),
            (4, 1, 2, 2),
            (8, 1, 0, 42),
            (9, 0, 0, 0),
        ],
    );
    let mut events = bounded;
    events.extend([(10, 0, 0, 0), (11, 0, 0, 0), (7, 0, 0, wait)]);
    let mut x = 0xaabbccdd_u64;
    for _ in 0..140 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let op = [4, 4, 4, 4, 4, 5, 6, 7, 8, 8, 10, 11][(x >> 32) as usize % 12];
        let at = if op == 7 { wait + x % 23 } else { x % 23 };
        events.push((op, (x % 9 + 1) as u32, (x >> 16) % 7, at));
    }
    events.push((9, 0, 0, 0));
    trace(out, "random", &events);
}
