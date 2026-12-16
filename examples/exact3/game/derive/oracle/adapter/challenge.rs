use exact_game_asset::Picture;
use exact_game_core::{Data, Look, Tick, Track, data::{Reader, Writer}};

#[derive(Clone,Copy,gd_macro::Data)]
enum Record {
    #[data(retired=[42,43])]
    Item(#[data(unit="ticks")] u8),
    LongerName,
}
#[derive(Clone,PartialEq)]
struct Glow(Track<f32>);
gd_macro::components! { looks:[Glow], tracks:[Glow(0)] }
gd_macro::assets! { CUP: Picture = "cup.png", facts(size); }
#[gd_macro::development_commands]
#[derive(Clone,Copy,exact_game_derive::Data)]
enum Commands { Run }
#[gd_macro::development_only]
fn visible() {}
const LOOK: Option<exact_game_core::authoring::LookBake> = gd_macro::look_bytes!();
fn main() {
    gd_macro::development! { visible(); }
    let mut out=Writer::new();
    Record::Item(7).encode(&mut out);
    println!("{:?}",out.into_bytes());
    println!("{:?}",matches!(Record::decode(&mut Reader::new(&[0,0,0,0,7])),Ok(Record::Item(7))));
    let mut t=Track::constant(0.);
    t.start=Tick(123);
    println!("{:?}",Glow(t).until().map(|t|t.0));
}
