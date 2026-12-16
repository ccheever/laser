// Closed scalar used by both builds of the public-API game.
#[derive(Clone, Debug, PartialEq)]
pub struct Token(pub u32);
exact_game_core::components! {looks:[Token],}

#[derive(Clone, Copy, exact_game_core::Data)]
pub struct Style {
    pub value: u32,
}
exact_game_core::authored! { Styles { params: [], tables: [], looks: [Style => &["clear", "dark"]] } }

pub mod closed {
    include!(concat!(env!("TMPDIR"), "/closed.rs"));
}
