// Inputs of ffi/presentation_tests.rs, driven at the private Feedback boundary.
// Each event records all replies and a query for the indicated submission.
use super::*;
use feedback::{Feedback, Ticket};
use std::io::Write;

enum Op {
    New,
    Answer(usize, Option<f64>),
    Commit(usize, u64, u32),
    Abandon(usize),
    Poll,
    Timeout,
    Close,
}

use Op::*;

fn trace(file: &mut std::fs::File, label: &str, commands: Vec<Op>) {
    writeln!(file, "# {label}").unwrap();
    let mut book = Feedback::default();
    let mut tickets: Vec<Option<Ticket>> = vec![];
    let mut callbacks = vec![];
    let mut now = 0;
    let mut query = 0;
    for op in commands {
        let mut replies = vec![];
        let (kind, key, a, b) = match op {
            New => {
                let ticket = book.ticket();
                callbacks.push(ticket.callback());
                let index = tickets.len();
                tickets.push(Some(ticket));
                (0, index, 0, 0)
            }
            Answer(i, seconds) => {
                callbacks[i](seconds);
                (
                    1,
                    i,
                    seconds.map_or(0, f64::to_bits),
                    u32::from(seconds.is_some()),
                )
            }
            Commit(i, id, generation) => {
                book.commit(
                    SubmissionId(id),
                    generation,
                    tickets[i].take().unwrap(),
                    &mut replies,
                );
                query = id;
                (2, i, id, generation)
            }
            Abandon(i) => {
                drop(tickets[i].take().unwrap());
                (3, i, 0, 0)
            }
            Poll | Timeout | Close => {
                if matches!(op, Timeout) {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    now += 2_000_000_000u64;
                }
                let closing = matches!(op, Close);
                book.collect(&mut replies, closing);
                (4, 0, 0, u32::from(closing))
            }
        };
        let pending = book.has_pending() as u64;
        let contains = book.has_pending_submission(SubmissionId(query)) as u64;
        write!(
            file,
            "{kind} {key} {a} {b} {now} {query} {pending} {contains} {} {} {}",
            book.evicted(),
            book.capacity(),
            replies.len()
        )
        .unwrap();
        for reply in replies {
            let ReplyBody::Presentation(p) = reply.body else {
                panic!()
            };
            let (tag, at) = match p {
                Presentation::Presented { at } => (0, at),
                Presentation::PresentSkipped => (1, 0),
                Presentation::NotReported => (2, 0),
            };
            write!(
                file,
                " {} {} {tag} {at}",
                reply.submission.0, reply.generation
            )
            .unwrap();
        }
        writeln!(file).unwrap();
    }
}

#[test]
fn feedback_traces() {
    let mut f = vector_file("feedback.tsv");
    trace(
        &mut f,
        "arrival",
        vec![
            New,
            Commit(0, 1, 1),
            New,
            Commit(1, 2, 1),
            Answer(1, Some(2.5)),
            Answer(0, Some(0.0)),
            Answer(1, Some(3.0)),
            Poll,
            Poll,
        ],
    );
    let mut ops = vec![];
    for i in 0..600 {
        ops.extend([
            New,
            Commit(i, (i + 1) as u64, 1),
            Answer(i, Some((i + 1) as f64)),
            Poll,
        ]);
    }
    trace(&mut f, "bounded", ops);
    trace(
        &mut f,
        "provisional",
        vec![
            New,
            Commit(0, 1, 1),
            New,
            Answer(1, Some(1.0)),
            Abandon(1),
            New,
            Answer(2, None),
            Answer(0, Some(4.0)),
            Commit(2, 2, 1),
            Poll,
        ],
    );
    trace(
        &mut f,
        "reuse",
        vec![
            New,
            Commit(0, 9, 1),
            Close,
            New,
            Commit(1, 9, 2),
            Answer(0, Some(2.0)),
            Answer(1, Some(3.0)),
            Poll,
        ],
    );
    trace(
        &mut f,
        "timeout",
        vec![
            New,
            Commit(0, 1, 1),
            Poll,
            Timeout,
            Answer(0, Some(2.0)),
            Poll,
        ],
    );
    let mut ops = vec![];
    for i in 0..=feedback::LIMIT {
        ops.extend([New, Commit(i, i as u64 + 1, 1)]);
    }
    ops.extend([Answer(0, Some(1.0)), Poll, Close]);
    trace(&mut f, "oldest", ops);
    trace(
        &mut f,
        "edges",
        vec![
            New,
            Abandon(0),
            Answer(0, None),
            New,
            Commit(1, 0, u32::MAX),
            New,
            Commit(2, u64::MAX, 0),
            New,
            Commit(3, 2, 1),
            Answer(3, Some(f64::NAN)),
            Answer(2, Some(-1.0)),
            Answer(1, Some(0.000000001)),
            Close,
            Close,
        ],
    );
    trace(
        &mut f,
        "answer_before_eviction",
        vec![
            New,
            Commit(0, 1, 1),
            New,
            Commit(1, 2, 1),
            New,
            Commit(2, 3, 1),
            New,
            Commit(3, 4, 1),
            New,
            Answer(2, Some(1.0)),
            Commit(4, 5, 1),
            Close,
        ],
    );
    let mut seed = 0x98fb78fa9e45;
    for i in 0..8 {
        let mut ops = vec![];
        for j in 0..24 {
            ops.push(New);
            let k = rng(&mut seed) as usize % (j + 1);
            let value = f64::from_bits(rng(&mut seed));
            ops.push(Answer(k, Some(value)));
            if rng(&mut seed) % 4 == 0 {
                ops.push(Abandon(j));
            } else {
                ops.push(Commit(j, rng(&mut seed), i));
            }
            if rng(&mut seed) % 3 == 0 {
                ops.push(Poll);
            }
        }
        ops.push(Close);
        trace(&mut f, &format!("seed{i}"), ops);
    }
}

#[test]
fn duration() {
    let mut file = vector_file("duration.tsv");
    let mut seed = 0xb7dece52a0;
    let mut inputs = vec![
        0.0,
        -0.0,
        0.5e-9,
        1.5e-9,
        2.5e-9,
        -1.0,
        f64::INFINITY,
        f64::NAN,
        0.0009765625,
        0.0029296875,
        18446744073.709553,
        18446744073.70955,
    ];
    for exp in 990..1061 {
        let b = exp << 52;
        for mantissa in [0, 1, (1 << 52) - 1, rng(&mut seed) & ((1 << 52) - 1)] {
            inputs.push(f64::from_bits(b | mantissa));
        }
    }
    for s in inputs {
        let mut book = Feedback::default();
        let ticket = book.ticket();
        ticket.callback()(Some(s));
        let mut replies = vec![];
        book.commit(SubmissionId(1), 1, ticket, &mut replies);
        let ns = match replies[0].body {
            ReplyBody::Presentation(Presentation::Presented { at }) => at,
            ReplyBody::Presentation(Presentation::PresentSkipped) => 0,
            _ => panic!(),
        };
        writeln!(file, "{} {ns}", s.to_bits()).unwrap();
    }
}
