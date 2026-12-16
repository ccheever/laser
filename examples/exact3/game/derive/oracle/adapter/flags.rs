#[exact_game_derive::development_commands]
#[derive(Clone,Copy,exact_game_derive::Data)]
enum Commands { Run }
#[exact_game_derive::development_only]
fn label() -> &'static str {
    <Commands as exact_game_core::data::DevelopmentCommands>::NAME
}
#[cfg(not(any(debug_assertions,exact_game_development)))]
struct Commands;
#[cfg(not(any(debug_assertions,exact_game_development)))]
fn label() -> &'static str { "absent" }
fn main() { println!("{}",label()); }
