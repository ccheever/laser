use gd_macro::Data;
#[derive(Clone, Copy, Data)]
struct T(#[data(tag = 4294967295)] u8, u8);
fn main() { println!("{:?}", exact_game_core::data::encode(&T(1, 2))); }
