mod mine {
    use exact_game_asset::{Asset, Kind};
    pub struct Picture(pub u64);
    impl Picture { pub const fn named(_: &str) -> Picture { Picture(7) } }
    impl Asset for Picture { const KIND: Kind = Kind::Picture; }
}
gd_macro::assets! { CUSTOM: mine::Picture = "cup.png"; }
fn main() { println!("Picture({})", CUSTOM.0); }
