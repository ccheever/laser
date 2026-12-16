use exact_diag::Diagnostic;
use exact_session_host::{Answered as Hosted, Record, Through, Verdict};
use serde_json::Value;

fn fields(kind: u32, through: Option<&Through>, value: &[u8]) -> Value {
    let why = match through {
        Some(Through::Engine(why)) => Some(why.as_str()),
        _ => None,
    };
    let reason = why.unwrap_or("").as_bytes();
    let mut scratch = vec![0; 8 + reason.len()];
    let mut dst = vec![0; 64 + 6 * reason.len() + value.len()];
    let n =
        crate::k::ses_cli_step_fields(kind, why.is_some(), reason, value, &mut scratch, &mut dst)
            .unwrap();
    assert!(n > 0);
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}

pub fn step(
    host: &str,
    record: Record,
    mut on: impl FnMut(Record) -> Result<Hosted, Diagnostic>,
    checkpoint: impl FnOnce() -> String,
) -> Result<(Value, String), Diagnostic> {
    let ticket = match &record {
        Record::Reply { capability, .. } => Some(capability.ticket),
        _ => None,
    };
    let mut command = Some(record);
    let mut state = [0u32; 6];
    let mut before = vec![];
    let mut after = vec![];
    let mut items = vec![];
    let mut ordinals = vec![];
    let mut failed = None;
    let mut pending = None;
    let mut verdict = Verdict::Accepted;
    let mut through = None;
    let mut value = vec![];
    let mut cause = None;
    let mut cancelled = vec![];
    let mut url = String::new();
    let mut tag = 0;
    loop {
        let action = crate::k::ses_cli_step(
            state[0],
            tag,
            verdict as u32,
            ticket.is_some(),
            failed.is_none(),
            &before,
            &after,
            &mut state,
            &mut ordinals,
        )
        .unwrap();
        assert_eq!(action, state[0] as i64);
        let op = match action {
            1 | 3 => Record::Requests,
            2 => command.take().unwrap(),
            4 => Record::Cancelled,
            5 => Record::Url,
            6 => {
                let work: Vec<_> = ordinals[..state[4] as usize]
                    .iter()
                    .map(|&i| result::released(&items[i as usize]))
                    .collect();
                let (mut object, text) = result::settled_at(
                    &checkpoint(),
                    &url,
                    &work,
                    &cancelled,
                    Verdict::ALL.get(state[2] as usize).copied(),
                    cause.as_deref(),
                );
                let extras = fields(state[3], through.as_ref(), &value);
                object
                    .as_object_mut()
                    .unwrap()
                    .extend(extras.as_object().unwrap().clone());
                return Ok((object, text));
            }
            7 => return Err(linked::refused(9, verdict as u64, "the input", None)),
            8 => return Err(linked::refused(9, verdict as u64, "the answer", None)),
            9 => return Err(linked::refused(10, ticket.unwrap(), "", Some(host))),
            10 => return Err(failed.take().unwrap()),
            11 => {
                return Err(linked::refused(
                    1,
                    0,
                    "the host answered another kind",
                    None,
                ));
            }
            12 => {
                return Err(linked::refused(
                    1,
                    0,
                    &format!(
                        "the host answered another kind: {:?}",
                        pending.take().unwrap()
                    ),
                    None,
                ));
            }
            _ => panic!("invalid K host request"),
        };
        tag = match (action, on(op)) {
            (_, Err(d)) => {
                failed = Some(d);
                0
            }
            (1, Ok(Hosted::Requests(w))) => {
                before = w.iter().map(|w| w.capability.ticket).collect();
                7
            }
            (3, Ok(Hosted::Requests(w))) => {
                after = w.iter().map(|w| w.capability.ticket).collect();
                ordinals.resize(w.len(), 0);
                items = w;
                7
            }
            (
                2,
                Ok(Hosted::Scrolled {
                    position,
                    through: t,
                }),
            ) => {
                value = serde_json::to_vec(&position).unwrap();
                through = Some(t);
                1
            }
            (2, Ok(Hosted::Clocked { now_ms })) => {
                value = serde_json::to_vec(&now_ms).unwrap();
                2
            }
            (
                2,
                Ok(Hosted::Input {
                    verdict: v,
                    through: t,
                }),
            ) => {
                through = Some(t);
                verdict = v;
                3
            }
            (2, Ok(Hosted::Replied(v))) => {
                verdict = v;
                4
            }
            (2, Ok(Hosted::ReplyCommitRefused { cause: c })) => {
                cause = Some(c);
                5
            }
            (2, Ok(Hosted::ReplyRefused { cause: c })) => {
                cause = Some(c);
                6
            }
            (4, Ok(Hosted::Cancelled(c))) => {
                cancelled = c;
                8
            }
            (5, Ok(Hosted::Url(u))) => {
                url = u;
                9
            }
            (_, Ok(other)) => {
                pending = Some(other);
                0
            }
        };
    }
}
