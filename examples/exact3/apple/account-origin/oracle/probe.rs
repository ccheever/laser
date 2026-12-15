// Compile the production adapter unchanged twice against two K libraries.
// Each output must follow its own K result, even when the input is identical.
use exact_apple_account_origin::Answer;
use exact_apple_auth::SheetEnd;
use exact_engine_api::FailureKind;
mod k {
    include!(env!("AO_BINDINGS"));
}
include!(concat!(env!("AO_ORACLE"), "/adapter/lossy.rs"));
include!(concat!(env!("AO_ORACLE"), "/adapter/utf8.rs"));
include!(concat!(env!("AO_ORACLE"), "/adapter/completion.rs"));

fn main() {
    let input = b"a\xff";
    println!("ao_lossy {}", lossy(input));
    println!("ao_view_text {}", view_text(input).unwrap_err());
    println!("ao_sheet {}", sheet(0) as u32);
    let Answer::Failed { kind, .. } = answer_for_host(-2, None, Vec::new()) else {
        panic!()
    };
    println!(
        "ao_response {}",
        match kind {
            FailureKind::Timeout => "timeout",
            FailureKind::Refused => "refused",
            _ => panic!(),
        }
    );
    let Answer::Failed {
        kind: FailureKind::Refused,
        message,
    } = answer_for_host(200, None, Vec::new())
    else {
        panic!()
    };
    println!("ao_header_error {message}");
}
