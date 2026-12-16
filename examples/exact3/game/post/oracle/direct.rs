use exact_game_post::*;
mod presets {
    include!(concat!(env!("RUST_TREE"), "/game/post/src/presets/tests.rs"));
}
mod declarations {
    include!(concat!(env!("RUST_TREE"), "/game/post/tests/declaration.rs"));
}
