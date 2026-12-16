// Run the same commands against the original model and a real K session.
// All private offsets stay on the K side of the shared interface.
use exact_model::{fixtures::Fixture, *};
use std::fmt::Write;
include!(concat!(env!("S"), "/abi/model.rs"));
mod client {
    include!(concat!(env!("S"), "/shared/abi/client.rs"));
}

fn main() {
    let mut tags = String::new();
    for &v in Verdict::ALL {
        writeln!(tags, "{v:?}\t{}\t{}", v as u32, u8::from(v.delivered())).unwrap();
    }
    std::fs::write(std::env::var("S").unwrap() + "/shared/verdicts.tsv", tags).unwrap();
    let mut sessions = 0;
    let mut views = 0;
    let mut found = 0;
    let mut prior_generation = 0;
    let mut prior_session = 0;
    let mut kinds = [0; 4];
    let mut live = vec![0; 32768];
    let mut work = live.clone();
    let mut dst = vec![0; 32768];
    for f in Fixture::ALL {
        for ns in [0, 100, u64::MAX] {
            for press in [PressMode::Posted, PressMode::Synchronous] {
                let mut reference = Model::new(f, ns, press);
                let mut row = [0; 10];
                assert_eq!(
                    model_session(
                        &mut live,
                        &mut work,
                        &[],
                        &mut dst,
                        1,
                        f as u32,
                        press as u32,
                        ns,
                        0,
                        0,
                        0
                    ),
                    Ok(0)
                );
                assert_eq!(client::read_model_view(&live, 1, &mut row), Ok(1));
                assert_eq!(&row[..3], &[ns, 0, u32::MAX as u64]);
                sessions += 1;
                for command in f.setup().into_iter().chain([
                    Command::Reload,
                    Command::Suspend,
                    Command::Resume,
                    Command::End,
                    Command::Restore,
                    Command::Drain,
                    Command::Drop(1),
                ]) {
                    let text = command.to_text();
                    let response = reference.step(command);
                    let code = model_session(
                        &mut live,
                        &mut work,
                        text.as_bytes(),
                        &mut dst,
                        2,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    )
                    .unwrap();
                    assert_eq!(code >> 32, 0, "{f:?} {text}");
                    let o = &response.observation;
                    for ticket in [0, 1, 2, 3, u64::MAX] {
                        let status = client::read_model_view(&live, ticket, &mut row).unwrap();
                        assert_eq!(
                            &row[..3],
                            &[o.session, o.generation, response.verdict as u64],
                            "{f:?} {text}"
                        );
                        views += 1;
                        if let Some(cap) = reference.capability(ticket) {
                            let info = cap.info();
                            let (kind, recovery) = match info.kind() {
                                Kind::OneShot => (0, 0),
                                Kind::Subscription => (1, 0),
                                Kind::Durable(v) => (2, v as u64),
                            };
                            kinds[(kind + recovery) as usize] += 1;
                            found += 1;
                            prior_session += usize::from(info.session() != o.session);
                            prior_generation += usize::from(info.generation() != o.generation);
                            assert_eq!(status, 2);
                            assert_eq!(
                                &row[3..],
                                &[
                                    info.ticket(),
                                    info.session(),
                                    info.generation(),
                                    info.owner(),
                                    kind,
                                    recovery,
                                    info.class() as u64
                                ],
                                "{f:?} {text}"
                            );
                        } else {
                            assert_eq!(status, 1);
                        }
                    }
                }
                assert_eq!(
                    model_session(&mut live, &mut work, &[], &mut dst, 13, 0, 0, 0, 0, 0, 0),
                    Ok(0)
                );
                let before = row;
                assert_eq!(client::read_model_view(&live, 1, &mut row), Ok(0));
                assert_eq!(before, row);
            }
        }
    }
    assert!(kinds.iter().all(|n| *n > 0) && prior_generation > 0 && prior_session > 0);
    println!(
        "matched {sessions} sessions {views} views {found} issued {prior_session} older sessions {prior_generation} older generations"
    );
}
