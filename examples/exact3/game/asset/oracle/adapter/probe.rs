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
    let list = asset::list();
    println!("{} {} {}", list.id.0, list.name, list.resources.len());
}
