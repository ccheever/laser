use exact_game_core::*;
include!("fixture.rs");
fn record<const CASE: u8>() {
    let ok = Sim::new::<Registered<CASE, false>>((), 0, Identity::default()).is_ok();
    println!("{CASE} {ok}");
}
fn main() {
    record::<0>();
    record::<1>();
    record::<2>();
    record::<3>();
}
