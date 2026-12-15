// The private mutant library substitutes two unmodified Rust function bodies.
// The correct Rust answer would satisfy every vector, so check the witness.
use origin_private::time::{Place, WallTime};
fn refused(name: &str, body: impl FnOnce() + std::panic::UnwindSafe) {
    let payload = std::panic::catch_unwind(body).expect_err("bypass accepted");
    let why = payload.downcast_ref::<String>().unwrap();
    assert_eq!(why, &format!("K skipped in {name}"));
    println!("{why}");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    refused("Place::validate", || {
        let _ = Place::default().validate();
    });
    refused("WallTime::field", || {
        let _ = WallTime::default().field("utcOffset");
    });
}
