use super::super::{Between, SourceEdit};
use super::*;
use exact_engine_api::Arrival;
use serde_json::{json, Value};

#[test]
fn history_oracle() {
    history_short_turns();
    history_release_pages();
    let mut rows = vec![];
    // Reader resize and dialog reset, plus independent absent, empty and present edits.
    let mut viewport = exact_engine_api::DEFAULT_VIEWPORT;
    viewport.width = 600.;
    let resize = Op::Resize(viewport);
    let mut seed = 7123u32;
    for i in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let slot = [1, u32::MAX, seed][i % 3];
        let at = [0, 2, u64::MAX][i % 3];
        let entry = match i / 3 {
            0 => Between::ResetPresentation,
            1 => Between::Resize(
                resize.clone(),
                (i != 3).then(|| Arrival::try_from(5.).unwrap()),
            ),
            _ => Between::Call {
                op: Op::TakeRevision,
                edit: [None, Some(""), Some("draft")][i % 3].map(String::from),
                source: match i % 3 {
                    0 => None,
                    1 => Some(SourceEdit::Declaration(
                        exact_session_host::selection::Place {
                            file: "app.contract".into(),
                            start: 0,
                            end: 1,
                        },
                    )),
                    _ => Some(SourceEdit::Argument(
                        crate::api::EditPlace {
                            file: "app.contract".into(),
                            start: 0,
                            end: 1,
                            was: "x".into(),
                        },
                        "y".into(),
                    )),
                },
            },
        };
        let (tag, arrival, src) = match &entry {
            Between::Call { source, .. } => (
                0,
                false,
                source.as_ref().map(|s| match s {
                    SourceEdit::Declaration(_) => 0,
                    SourceEdit::Argument(..) => 1,
                }),
            ),
            Between::Resize(_, a) => (1, a.is_some(), None),
            Between::ResetPresentation => (2, false, None),
        };
        rows.push(json!([
            "between",
            at,
            tag,
            slot,
            arrival,
            src,
            entry.call().is_some(),
            entry.edit()
        ]));
    }
    observe(&mut rows);
    messages(&mut rows);
    std::fs::write(
        std::env::var_os("HISTORY_ROWS").unwrap(),
        rows.iter()
            .map(|r: &Value| format!("{r}\n"))
            .collect::<String>(),
    )
    .unwrap();
}
