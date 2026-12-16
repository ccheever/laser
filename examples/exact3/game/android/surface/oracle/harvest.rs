// Insert the unedited associated constant. The comparison observes only
// the identity of each callback, never a request to open a game or window.
#![allow(non_upper_case_globals)]
mod exact_game_drift { pub const hosted_from_args: u32 = 1; }
mod exact_game_greybox { pub const hosted_from_args: u32 = 2; }
struct Registered {
    name: &'static str,
    hosted: u32,
    bundle_sha256: Option<&'static str>,
    hosted_with_assets: Option<u32>,
}
include!(env!("TINY_TABLE"));
include!("registry.rs");
fn main() {
    emit(GAMES.iter().map(|g|
        (g.name.to_owned(),g.hosted,g.bundle_sha256.is_some(),g.hosted_with_assets.is_some())
    ).collect())
}
