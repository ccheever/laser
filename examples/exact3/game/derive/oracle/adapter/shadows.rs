use exact_game_asset::{Asset,Kind};
macro_rules! shadow {
    ($ty:ident,$value:expr) => {
        struct $ty { marker: u8 }
        impl $ty { const fn named(_: &str) -> Self { Self { marker: $value } } }
        impl Asset for $ty { const KIND: Kind = Kind::$ty; }
    }
}
shadow!(Picture, 7);
shadow!(Sound, 8);
shadow!(Rectangle, 9);
shadow!(Texture, 10);
shadow!(Model, 11);
type Alias = exact_game_asset::Picture;
gd_macro::assets! {
    A: Picture = "cup.png";
    B: Sound = "cup.png";
    C: Rectangle = "no separator";
    D: Texture = "cup.png";
    E: Model = "cup.png";
    PIC: ::exact_game_asset::Picture = "cup.png";
    ALIAS: Alias = "cup.png";
    RECT: ::exact_game_asset::Rectangle = "a#bcπ#😃";
}
fn main() {
    assert_eq!(PIC, ALIAS);
    println!("{:?} {:?} {:?}", [A.marker,B.marker,C.marker,D.marker,E.marker], PIC, RECT);
}
