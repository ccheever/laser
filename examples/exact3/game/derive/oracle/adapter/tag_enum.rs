#[derive(Clone, Copy, gd_macro::Data)]
enum Choice { #[data(tag=4294967295)] Max, #[data(tag=6)] Next }
fn main() { println!("{:?}", exact_game_core::data::encode(&Choice::Next)); }
