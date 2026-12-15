use crate::{run_stdio_jsonl, ReloadOutcome};
use std::io::Cursor;
pub fn run() {
    let mut s = new_session();
    for input in [
        b"\r\n\n".as_slice(),
        b"?\n",
        b"\xff\n",
        b"null",
        b"{}\r\n\r\n?\n\xff",
    ] {
        let mut reply = Vec::new();
        run_stdio_jsonl(&mut s, Cursor::new(input), &mut reply).unwrap();
        let reply = String::from_utf8(reply).unwrap();
        let mut row = vec![u8::try_from(input.len()).unwrap()];
        row.extend(input);
        for line in reply.lines() {
            row.push(if line.contains("not valid UTF-8") {
                1
            } else if line.contains("unexpected byte") {
                2
            } else if line.contains("object") {
                3
            } else if line.contains("missing 'op'") {
                4
            } else {
                panic!("{line}")
            });
        }
        crate::emit("stream", &row);
    }
    let bytes = s.save_bytes();
    for len in [0, 7, 8, 11, 12, 27, 28] {
        let header = &bytes[..len];
        check_header(header);
    }
    for version in [2u32, 3, 4, 5, 6, u32::MAX] {
        let mut header = bytes[..28].to_vec();
        header[8..12].copy_from_slice(&version.to_le_bytes());
        check_header(&header);
    }
    check_header(&[0; 28]);
    for n in [0u64, 1, 2, 6, 6001] {
        for held in [&bytes[..], b"bad"] {
            let mut row = n.to_le_bytes().to_vec();
            row.push((held == b"bad") as u8);
            match s.verify_held_save(held, n, &[], None) {
                Ok(r) => {
                    row.push(match r.outcome {
                        ReloadOutcome::Continued => 0,
                        ReloadOutcome::Restored => 1,
                        ReloadOutcome::Restarted => 2,
                    });
                    row.push(r.refusal.is_some() as u8);
                    row.push(r.identity_changed as u8);
                    row.extend(r.end_tick.to_le_bytes());
                }
                Err(PlaytestError::BudgetExceeded { .. }) => row.push(3),
                _ => unreachable!(),
            }
            crate::emit("held", &row);
        }
    }
    s.press(Player(0), "right").unwrap();
    s.step(2).unwrap();
    let capsule = s.export_capsule_bytes().unwrap();
    for logic in [7u64, 8] {
        for limit in [1u64, 2, 3] {
            let mut session = PlaytestSession::<TestGame, _>::new(
                TestArgs::default(),
                42,
                Identity { logic, content: 1 },
                TestAdapter,
            )
            .unwrap();
            session.set_max_step_budget(limit).unwrap();
            for compare in [false, true] {
                let result = if compare {
                    session.compare_capsule_bytes(&capsule, &capsule)
                } else {
                    session.replay_capsule_bytes(&capsule)
                };
                let mut row = logic.to_le_bytes().to_vec();
                row.extend(limit.to_le_bytes());
                row.push(compare as u8);
                row.push(match result {
                    Ok(r) if r.matched && r.end_tick == 2 => 0,
                    Err(PlaytestError::InputRefused(m)) if m.contains("identity") => 1,
                    Err(PlaytestError::BudgetExceeded { .. }) => 3,
                    other => panic!("{other:?}"),
                });
                crate::emit("capsule", &row);
            }
        }
    }
}

fn check_header(header: &[u8]) {
    for identity in [
        Identity { logic: 7, content: 1 },
        Identity { logic: 8, content: 1 },
        Identity { logic: 7, content: 2 },
    ] {
        let mut row = identity.logic.to_le_bytes().to_vec();
        row.extend(identity.content.to_le_bytes());
        let changed = exact_game_core::Sim::identity_of(header).is_ok_and(|id| id != identity);
        row.push(changed as u8);
        row.extend(header);
        crate::emit("identity", &row);
    }
}
