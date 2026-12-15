// The WebGame identity, which only the Wasm exports read, equals the
// identity a save carries. Runs on unmodified Rust and on the K adapter.
use exact_game_starter_2d::{TheGame, IDENTITY};
use exact_game_web::WebGame;

#[test]
fn web_identity_is_the_saved_identity() {
    let id = <TheGame as WebGame>::identity();
    assert_eq!(id.logic, IDENTITY.logic);
    assert_eq!(id.content, IDENTITY.content);
}
