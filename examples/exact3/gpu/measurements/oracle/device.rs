// An instrumented host shared unchanged by the stock and adapted modules.
#[path = "measurements/frame_blocks.rs"]
mod blocks;
#[path = "measurements/canvas.rs"]
mod canvas;
#[path = "measurements/pipelines.rs"]
mod pipelines;
#[path = "measurements/quads.rs"]
mod quads;
#[path = "measurements/readback.rs"]
mod readback;
#[path = "measurements/quad_recording.rs"]
mod recording;
use exact_gpu_device::*;
use std::collections::VecDeque;
mod ffi {
    pub fn thread_cpu_ns() -> u64 {
        0
    }
}
struct Host {
    trace: Vec<(u64, Frame)>,
    polls: VecDeque<Vec<Reply>>,
    seen: usize,
}
impl Device for Host {
    fn capabilities(&self) -> Capabilities {
        Default::default()
    }
    fn generation(&self) -> u32 {
        1
    }
    fn compiles_source(&self) -> bool {
        true
    }
    fn submit(&mut self, id: SubmissionId, f: &Frame) {
        self.trace.push((id.0, f.clone()))
    }
    fn poll(&mut self) -> Vec<Reply> {
        self.seen += 1;
        self.polls.pop_front().expect("unexpected extra poll")
    }
}
fn host(batches: Vec<Vec<Reply>>) -> Host {
    Host {
        trace: vec![],
        polls: batches.into(),
        seen: 0,
    }
}
fn reply(id: u64, body: ReplyBody) -> Reply {
    Reply {
        submission: SubmissionId(id),
        generation: 1,
        body,
    }
}
fn commit(id: u64) -> Reply {
    reply(id, ReplyBody::Committed)
}
fn pixels(id: u64, bytes: Vec<u8>) -> Reply {
    reply(
        id,
        ReplyBody::Readback {
            id: 1,
            width: 256,
            height: 256,
            format: Format::Rgba8Unorm,
            bytes,
        },
    )
}
fn ready(i: u32) -> Reply {
    reply(1, ReplyBody::PipelineReady(Handle::new(i, 1)))
}
fn run(name: &str, mut d: Host, op: impl FnOnce(&mut Host) -> Vec<u8>) {
    let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(&mut d)));
    let refusal = answer.as_ref().err().map(|p| {
        p.downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| p.downcast_ref::<&str>().copied())
            .unwrap()
    });
    let answer = answer.as_ref().ok();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    use std::hash::{Hash, Hasher};
    for (id, f) in &d.trace {
        id.hash(&mut hasher);
        encode(f).hash(&mut hasher);
    }
    answer.hash(&mut hasher);
    println!(
        "{name} {} {} {} {}\t{refusal:?}",
        answer.is_some(),
        d.trace.len(),
        d.seen,
        hasher.finish()
    );
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let frame = canvas::canvas(1, 256, 256);
    for (name, polls) in [
        ("block", vec![vec![commit(1), commit(9)], vec![commit(10)]]),
        ("uncommitted", vec![vec![commit(8)]]),
        (
            "lost",
            vec![vec![
                commit(9),
                reply(9, ReplyBody::DeviceLost { generation: 1 }),
            ]],
        ),
    ] {
        run(name, host(polls), |d| {
            let mut id = 8;
            let t = blocks::block(d, &frame, 2, &mut id);
            assert_eq!(t[0], 0.);
            assert_eq!(t[1], t[2]);
            id.to_le_bytes().to_vec()
        });
    }
    run(
        "drain",
        host(vec![
            vec![commit(4), pixels(9, vec![1])],
            vec![pixels(4, vec![2])],
        ]),
        |d| {
            let mut id = 3;
            blocks::drain(d, &mut id);
            id.to_le_bytes().to_vec()
        },
    );
    let good: Vec<_> = (0..24).rev().map(ready).collect();
    for (name, last) in [
        ("first", vec![commit(1)]),
        ("again", vec![commit(1), commit(1)]),
        ("wrong", vec![commit(2)]),
        ("duplicate", vec![ready(1)]),
        ("range", vec![ready(24)]),
        ("other", vec![pixels(1, vec![])]),
    ] {
        run(name, host(vec![good.clone(), last]), |d| {
            blocks::first(d, &pipelines::pipelines(u64::MAX));
            vec![]
        });
    }
    let mut read = canvas::read(1);
    read.commands.extend(canvas::read(2).commands);
    for (name, last) in [
        ("read", vec![pixels(8, vec![4, 2]), commit(8)]),
        ("other submission", vec![commit(3)]),
        ("overflow", vec![pixels(8, vec![]), pixels(8, vec![])]),
        (
            "fault",
            vec![reply(
                8,
                ReplyBody::Fault {
                    command_index: None,
                    reason: "fault".into(),
                },
            )],
        ),
    ] {
        run(
            name,
            host(vec![
                vec![
                    pixels(8, vec![5]),
                    reply(
                        8,
                        ReplyBody::PassTime {
                            pass: 1,
                            nanos: None,
                        },
                    ),
                ],
                last,
            ]),
            |d| readback::run(d, SubmissionId(8), &read),
        );
    }
    let wire = encode(&recording::quad_frame());
    let image: Vec<u8> = [
        ([0, 0, 0, 255], 52736),
        ([255, 0, 0, 255], 9600),
        ([0, 255, 0, 255], 3200),
    ]
    .into_iter()
    .flat_map(|(x, n)| x.repeat(n))
    .collect();
    for (name, change) in [
        ("ok", 0),
        ("black", 1),
        ("red", 2),
        ("green", 3),
        ("short", 4),
        ("wire", 5),
    ] {
        let mut data = image.clone();
        let mut w = wire.clone();
        match change {
            1 => data[0] = 1,
            2 => data[52736 * 4] = 1,
            3 => data[62336 * 4 + 1] = 1,
            4 => {
                data.pop();
            }
            5 => w[0] = 0,
            _ => {}
        }
        run(
            name,
            host(vec![vec![commit(1)], vec![pixels(1, data)]]),
            |d| {
                quads::check(d, &w);
                vec![]
            },
        );
    }
}
