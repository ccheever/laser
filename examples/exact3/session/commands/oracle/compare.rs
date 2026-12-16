use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_session::api;
include!("private/close.rs");
mod k {
    include!("private/bindings.rs");
}
mod linked {
    include!("private/adapter.rs");
}

fn main() {
    let mut n = 0;
    for line in include_str!("private/vectors.jsonl").lines() {
        let (left, stock): (api::Ended, Vec<Diagnostic>) = serde_json::from_str(line).unwrap();
        assert_eq!(linked::not_saved(&left), stock);
        let messages = edits_not_saved(&left)
            .into_iter()
            .map(|d| d.message)
            .collect::<Vec<_>>();
        assert_eq!(linked::summary(&left), messages.join("\n"));
        n += 1;
    }
    println!("{n} matched");
}
