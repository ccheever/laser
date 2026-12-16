#[cfg(adapted)]
use crate::ses_bindings as k;
use exact_session_host::selection::{Absence, Place, Selected, Selection, StaleSelection};
use serde_json::json;
include!("edit_refusal.rs");
#[cfg(adapted)]
include!("notice_adapter.rs");
#[cfg(not(adapted))]
include!("stock_notice.rs");

include!("site_cases.rs");
pub fn cases() {
    current_sites();
    let range = exact_diag::Range::in_text("part.contract", "a\n🌱z", 2, 6);
    for text in [
        "",
        "\0\n🪴",
        "The held selection no longer names a mounted node",
        "The component use has no authored source. Reopen the app before editing.",
    ] {
        for tag in 1..=6 {
            let value = match tag {
                1 => Some(Refusal::Type(text.into())),
                2 => Some(Refusal::Target(text.into())),
                3 => Some(Refusal::TargetAt(text.into(), range.clone())),
                4 => Some(Refusal::Compile(text.into())),
                5 => Some(Refusal::Expectation(text.into(), range.clone())),
                _ => None,
            };
            let diag = match &value {
                Some(item) => {
                    assert_eq!(item.message(), text);
                    item.diagnostic()
                }
                None => no_selection(text),
            };
            let exact_diag::Action::Command { argv } = &diag.fixes[0].action else {
                panic!()
            };
            assert_eq!(diag.fixes.len(), 1);
            assert!(diag.range.is_none() || diag.range.as_ref() == Some(&range));
            println!(
                "{}",
                json!([
                    "notice",
                    tag,
                    text,
                    diag.id,
                    diag.message,
                    diag.range.is_some(),
                    diag.lost,
                    diag.fixes[0].title,
                    argv
                ])
            );
        }
    }
    let place = Place {
        file: "part.contract".to_owned(),
        start: 2,
        end: 6,
    };
    let selected:Selected=serde_json::from_value(json!({"node":{"site":47,"node":13,"keys":["row"],"use_id":8,"test_id":"player"},"place":place,"source_revision":"r0","presented_revision":77})).unwrap();
    let cases = [
        Selection::Mounted(selected.clone()),
        Selection::Absent {
            reason: Absence::Unselected,
        },
        Selection::Absent {
            reason: Absence::NotMounted,
        },
        Selection::Absent {
            reason: Absence::Ambiguous,
        },
        Selection::Absent {
            reason: Absence::ForeignPublication,
        },
        Selection::Stale(StaleSelection::at(&place, "r1", "r2")),
    ];
    for (i, input) in cases.into_iter().enumerate() {
        let result = held(input);
        if let Ok(ref actual) = result {
            assert_eq!(actual, &selected);
        }
        println!("{}", json!(["held", i + 1, result.err()]));
    }
}
