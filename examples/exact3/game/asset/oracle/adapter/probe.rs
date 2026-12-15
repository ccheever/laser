// Run the same client against the stock crate and against the ABI overlay.
use exact_game_asset::{self as asset, Fact, Facts, Model, Picture, Rectangle, Sound, Texture};
use exact_game_core::{
    data::{self as d, Named, Reader, SavedField, Wire},
    Registration,
};
use std::fmt::Debug;

fn exercise<T: SavedField + Named + Debug>(v: T) {
    let bytes = d::encode(&v);
    let d::Shape::Record(r) = T::shape() else {
        unreachable!()
    };
    let d::About::Record(short, a) = T::about() else {
        unreachable!()
    };
    let mut w = d::Writer::new();
    T::shape().encode(&mut w);
    println!(
        "{short} {} {} {:?} {} {:?} {:?}",
        r.name,
        r.id,
        a.form,
        T::INLINE,
        w.as_bytes(),
        bytes
    );
    for (field, told) in r.fields.iter().zip(a.fields) {
        println!(
            "{} {} {} {:?}",
            field.tag,
            field.name,
            told.unit,
            std::mem::discriminant(&(told.about)())
        );
    }
    let mut input = bytes.clone();
    input.extend([17, 23]);
    for end in 0..=input.len() {
        let mut read = Reader::new(&input[..end]);
        let mut skip = Reader::new(&input[..end]);
        println!(
            "{:?} {} {:?} {}",
            T::decode(&mut read),
            read.position(),
            T::skip(&mut skip),
            skip.position()
        );
    }
    for tags in [vec![], (0..r.fields.len() as u32).rev().collect(), vec![9]] {
        let mut wire = Wire::default();
        wire.record(r.id, &tags);
        let mut read = Reader::evolving(&bytes, &wire);
        let mut skip = Reader::evolving(&bytes, &wire);
        println!(
            "{:?} {} {:?} {}",
            T::decode(&mut read),
            read.position(),
            T::skip(&mut skip),
            skip.position()
        );
    }
}
fn main() {
    declarations::compare();
    let path = std::hint::black_box("tiles/é#oak#north");
    let rect = Rectangle::named(path);
    exercise(rect);
    exercise(Picture::named(path));
    exercise(Model::named(path));
    exercise(Sound::named(path));
    println!(
        "{:?} {} {}",
        Texture::named(path),
        rect.frame(),
        asset::key(u64::MAX)
    );
    let row = Fact {
        handle: 4321,
        asked: 7,
        width: 3,
        height: 4,
        frames: 8,
        ticks: 11,
    };
    exercise(row);
    exercise(Facts::new(vec![row, Fact::default()]));
    exercise(Facts::default());
    let reg = asset::register(Registration::new());
    for f in [vec![row, row], vec![Fact { asked: 0, ..row }]] {
        println!("{:?}", asset::resolve(Facts::new(f), &reg));
    }
    println!(
        "{:?} {}",
        reg.supplied_ids().collect::<Vec<_>>(),
        reg.lists().len()
    );
    let list = asset::list();
    println!("{} {} {}", list.id.0, list.name, list.resources.len());
}

mod declarations {
    use exact_game_asset::{
        assets,
        model_picture::{Encoding, EncodingSet},
        Rectangle, Refused, Sound, Texture,
    };
    assets! {
        MAP: Texture = "world.png";
        TREE: Rectangle = "world.png#tree";
        STEP: Sound = code "step", facts(ticks);
    }
    pub fn compare() {
        const CHAIN: usize = Encoding::Bc7.chain_bytes(512);
        const SET: u8 = EncodingSet::of(Encoding::Bc7).with(Encoding::Rgba8).bits();
        const ERR: (&str, &str) = (Refused::Short.code(), Refused::Absent.fix());
        const FRAME: u32 = TREE.frame();
        let side = std::hint::black_box(512);
        assert_eq!(CHAIN, Encoding::Bc7.chain_bytes(side));
        assert_eq!(
            SET,
            EncodingSet::of(Encoding::Bc7).with(Encoding::Rgba8).bits()
        );
        assert_eq!(ERR, (Refused::Short.code(), Refused::Absent.fix()));
        assert_eq!(FRAME, TREE.frame());
        println!("{MAP:?} {TREE:?} {STEP:?} {CHAIN} {SET} {ERR:?} {FRAME}");
        for d in ASSETS {
            println!(
                "{} {} {} {} {:?} {}",
                d.name, d.kind, d.code, d.path, d.facts, d.line
            );
        }
    }
}
