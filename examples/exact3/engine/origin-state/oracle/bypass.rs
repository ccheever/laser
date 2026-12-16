// The private mutant library substitutes two unmodified Rust function bodies.
// The correct Rust answer would satisfy every vector, so check the witness.
use origin_private::time::{Place, WallTime};
fn refused(expected: &str, body: impl FnOnce() + std::panic::UnwindSafe) {
    let payload = std::panic::catch_unwind(body).expect_err("bypass accepted");
    let why = payload.downcast_ref::<String>().unwrap();
    assert_eq!(why, expected);
    println!("{why}");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    refused("K skipped in Place::validate", || {
        let _ = Place::default().validate();
    });
    refused("K skipped in WallTime::field", || {
        let _ = WallTime::default().field("utcOffset");
    });
    refused(
        "K answer ignored in Place::validate",
        origin_private::audit::require_place,
    );
    refused(
        "K answer ignored in WallTime::field",
        origin_private::audit::require_wall,
    );
}
