#[path = "tests/door_schedules/subject.rs"]
mod subject;
use exact_model::{fixtures::Fixture, Answer, Call, Command, Completion, DoorSubject};
use subject::{Host, Subject, HOSTS};
fn main() {
    let mut bytes = Vec::new();
    for host in HOSTS {
        for case in 0..7 {
            let fixture = match case {
                0 | 1 => Fixture::Durable,
                2 => Fixture::Timer,
                3 | 4 => Fixture::Subscription,
                _ => Fixture::RetiredReply,
            };
            let mut s = Subject::new(fixture, host);
            let mut steps = fixture.setup();
            let deliver = |ticket, sequence| Command::Deliver {
                ticket,
                completion: Completion {
                    sequence,
                    answer: Answer::Value(7),
                },
            };
            let post = |action| Command::Call {
                owner: 3,
                call: Call::Posted,
                action,
            };
            match case {
                0 => steps.extend([
                    post(1),
                    Command::Drain,
                    Command::Reload,
                    deliver(2, 0),
                    deliver(1, 0),
                    deliver(1, 0),
                ]),
                1..=3 => steps.extend([
                    Command::RefuseNext,
                    deliver(1, 0),
                    deliver(1, 0),
                    deliver(1, 1),
                ]),
                4 => steps.extend([
                    Command::Suspend,
                    deliver(1, 0),
                    Command::Resume,
                    deliver(1, 1),
                    deliver(1, 0),
                    deliver(1, 0),
                    Command::RefuseNext,
                    deliver(1, 1),
                ]),
                _ => {
                    steps.extend([post(0), Command::Drain, deliver(2, 0)]);
                    if case == 5 {
                        steps.extend([Command::Drop(1), deliver(1, 0)])
                    } else {
                        steps.extend([deliver(1, 0), Command::Drop(1)])
                    }
                }
            }
            bytes.extend([case, (host == Host::Discard) as u8, steps.len() as u8]);
            for cmd in steps {
                if cmd == Command::Reload {
                    let d = s.core.door();
                    d.retire_scope(d.ui_scope()).unwrap();
                }
                let response = s.step(cmd);
                let r = &response.records[0];
                let obs = response.observation;
                let opt = |x: Option<&i64>| x.map_or(255, |&i| i as u8);
                bytes.extend([
                    response.verdict as u8,
                    obs.state[&0] as u8,
                    obs.state[&1] as u8,
                    obs.revision as u8,
                    obs.queued.len() as u8,
                    obs.refuse_next as u8,
                    s.retained(1) as u8,
                    s.retained(2) as u8,
                    s.core.door().live_timers() as u8,
                    r.released.first().copied().unwrap_or_default() as u8,
                    r.proposal.effects.first().map_or(255, |e| e.owner as u8),
                    opt(r.reads.get(&0)),
                    opt(r.reads.get(&1)),
                    r.proposal.writes.first().map_or(255, |w| w.value as u8),
                    r.proposal.writes.get(1).map_or(255, |w| w.value as u8),
                ]);
            }
        }
    }
    std::fs::write("schedules.bin", bytes).unwrap();
}
