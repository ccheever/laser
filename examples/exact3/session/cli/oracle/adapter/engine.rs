use exact_diag::Diagnostic;
use exact_engine_api::{Cause, Turn};
use exact_session::api::{Answer, Commit, Op, Range, Refused};
use serde_json::Value;

fn commit_detail(index: u64, commit: Option<&Commit>) -> String {
    let encoded = commit
        .map(|c| serde_json::to_vec(c).unwrap())
        .unwrap_or_default();
    let mut dst = vec![0; encoded.len() + 128];
    let n = crate::k::ses_cli_turn_refusal(index, &encoded, &mut dst).unwrap();
    assert!(n > 0);
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

pub fn settle(
    start: u64,
    delivered: Option<u64>,
    mut call: impl FnMut(Op) -> Result<Answer, Refused>,
    checkpoint: impl FnOnce() -> String,
) -> Result<(Value, String), Diagnostic> {
    let mut job = [0u64; 8];
    let mut turns: Vec<Turn> = vec![];
    let mut journal: Vec<exact_session::api::Recorded> = vec![];
    let mut work = vec![];
    let mut table = vec![];
    let mut released = vec![];
    let mut cancelled = vec![];
    let mut records = vec![];
    let mut current = vec![];
    let mut kept = vec![];
    let mut failed = None;
    loop {
        let action = crate::k::ses_cli_settle(
            job[0] as u32,
            failed.is_none(),
            start,
            delivered.is_some(),
            delivered.unwrap_or_default(),
            &table,
            &released,
            &cancelled,
            &records,
            &current,
            &mut job,
            &mut kept,
        )
        .unwrap();
        assert_eq!(action, job[0] as i64);
        let op = match action {
            1 => Op::Turns(job[1]),
            2 => Op::Record(Range::Since(None)),
            3 => Op::Outstanding,
            4 => {
                let url = job[4]
                    .checked_sub(1)
                    .map(|pos| turns[pos as usize].url.as_str())
                    .unwrap_or("");
                let items: Vec<_> = kept[..job[5] as usize]
                    .iter()
                    .map(|pos| result::released(&work[*pos as usize]))
                    .collect();
                return Ok(result::settled_at(
                    &checkpoint(),
                    url,
                    &items,
                    &cancelled[..job[7] as usize],
                    None,
                    None,
                ));
            }
            5 => {
                let turn = &turns[job[4] as usize - 1];
                let commit = job[5]
                    .checked_sub(1)
                    .map(|pos| &journal[pos as usize].commit);
                let label = commit_detail(turn.index, commit);
                return Err(linked::refused(9, turn.verdict as u64, &label, None));
            }
            6 => return Err(failed.take().unwrap()),
            _ => panic!("invalid K settlement request"),
        };
        match (action, call(op)) {
            (1, Ok(Answer::Turns(rows))) => {
                for turn in &rows {
                    let delivered = match &turn.cause {
                        Cause::Deliver(t) => Some(*t),
                        _ => None,
                    };
                    released.extend_from_slice(&turn.released);
                    cancelled.extend_from_slice(&turn.cancelled);
                    table.extend([
                        turn.index,
                        turn.verdict as u64,
                        delivered.is_some() as u64,
                        delivered.unwrap_or_default(),
                        released.len() as u64,
                        cancelled.len() as u64,
                    ]);
                }
                turns = rows;
            }
            (2, Ok(Answer::Record(rows))) => {
                records = rows.iter().map(|r| r.turn).collect();
                journal = rows;
            }
            (3, Ok(Answer::Work(rows))) => {
                current = rows.iter().map(|w| w.capability.ticket).collect();
                kept.resize(rows.len(), 0);
                work = rows;
            }
            (_, Ok(other)) => {
                failed = Some(linked::refused(
                    1,
                    0,
                    &format!("an answer of another kind: {other:?}"),
                    None,
                ))
            }
            (_, Err(r)) => failed = Some(linked::refused(r.code as u32, 0, &r.message, None)),
        }
    }
}
