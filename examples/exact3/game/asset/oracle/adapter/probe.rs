#[path="cases/regressions.rs"] mod regressions;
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
    for tags in [
        vec![],
        (0..u32::try_from(r.fields.len()).unwrap()).rev().collect(),
        vec![9],
    ] {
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
// A5: a caller may change a record's public width and height; the readers
// compute from the fields as they are, for both codings.
fn public_fields() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    use exact_game_asset::record::{self, Cut, Sampling};
    let flat = record::write_picture([2, 2], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &[0; 16]);
    let many: Vec<u8> = (0u8..16).collect();
    let coded = record::write_picture([2, 2], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &many);
    let few: Vec<u8> = [1u8, 2, 3, 4, 5, 6, 7, 8].repeat(2);
    let palette = record::write_picture([2, 2], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &few);
    // Past 256 colours a picture's rows are differences, not a palette.
    let rich: Vec<u8> = (0u32..17 * 16).flat_map(|i| i.wrapping_mul(2654435761).to_le_bytes()).collect();
    let rows = record::write_picture([17, 16], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &rich);
    let mut all = vec![0; 17 * 16 * 4];
    record::picture(&rows).unwrap().pixels_into(&mut all).unwrap();
    assert!(all == rich && rows.len() == 28 + all.len());
    for wire in [flat, coded, palette, rows] {
        for (w, h) in [(2, 2), (1, 2), (2, 1), (1, 1), (0, 2), (2, 0), (3, 1), (1, 4)] {
            let mut p = record::picture(&wire).unwrap();
            p.width = w;
            p.height = h;
            let mut out = Vec::new();
            // A field larger than the record's data is a panic on both sides.
            let shown = |f: &mut dyn FnMut() -> String| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| "panic".into())
            };
            for n in [0usize, 4, 8, 12, 16] {
                out.push(shown(&mut || {
                    let mut row = vec![0u8; n];
                    format!("{:?}{:?}", p.row_into(0, None, &mut row), row)
                }));
                out.push(shown(&mut || {
                    let mut all = vec![0u8; n];
                    format!("{:?}{:?}", p.pixels_into(&mut all), all)
                }));
            }
            println!("fields {w} {h} {} {:?} {:?}", p.pixel_bytes(), p.rect(0), out);
        }
    }
    std::panic::set_hook(hook);
}
fn main() {
    regressions::run(|name,row| println!("{name} {row:02x?}"));
    public_fields();
    accessors();
    staging_after_bound();
    frame_unchecked();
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

// Methods absent from the stock test call graph still need an integrated
// comparison. Use the same animation and shelf data as the independent suites.
fn accessors() {
    use asset::{
        animation::AnimatedModel,
        record::{self, ReadSeed},
        skeleton::Matrix,
    };
    use exact_game_core::math::Vec3;
    let mut bytes: Vec<u8> = include_str!(concat!(
        env!("RUST_TREE"),
        "/game/clips/tests/fixtures/indexed.hex"
    ))
    .split_whitespace()
    .flat_map(|s| {
        (0..s.len())
            .step_by(2)
            .map(move |i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
    })
    .collect();
    let model = AnimatedModel::read(&bytes).unwrap();
    let clip = model.clip(0).unwrap();
    println!(
        "{} {} {:?}",
        clip.curve(0, 0).unwrap().is_empty(),
        clip.node_count(),
        Matrix::IDENTITY.point(Vec3::new(1., -2., 3.))
    );
    let start = 40
        + u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize
        + model.node_count() as usize * 56;
    let joints = model.joint_count();
    assert!(joints > 0);
    let first = bytes[start..start + 56].to_vec();
    bytes.splice(start..start, first);
    bytes[16..20].copy_from_slice(&(joints + 1).to_le_bytes());
    println!("{:?}", AnimatedModel::read(&bytes).err());
    let shelf = asset::Shelf::default();
    println!(
        "{:?} {} {}",
        shelf.arrays(),
        shelf.ready(),
        shelf.seeded(ReadSeed::KeepersUnchecked)
    );
    shelf.seed(ReadSeed::KeepersUnchecked);
    let cat = asset::catalogue::write(256, [1, 1], &[], &[]);
    println!("{}", asset::Catalogue::read(&cat).unwrap().is_empty());
    let _a = asset::Arrival::begin(&shelf, cat, 1024).unwrap();
    shelf.keep(55, [32, 8]);
    println!(
        "{:?} {} {} {:?}",
        shelf.arrays(),
        shelf.ready(),
        shelf.seeded(ReadSeed::KeepersUnchecked),
        shelf
            .kept()
            .iter()
            .map(|r| (r.handle, r.name, r.size))
            .collect::<Vec<_>>()
    );
    let pcm = record::write_sound(48000, 1, &[1, 2]);
    println!(
        "{} {}",
        record::sound(&pcm).unwrap().is_empty(),
        Facts::default().rows().len()
    );
}

// Seeding WrittenWhole sizes the staging for the largest picture; a bound
// given after it sizes the staging to the bound again, and a step then
// indexes past it. Both crates must agree on each step and on the panic.
fn staging_after_bound() {
    use asset::{
        catalogue, record::{self, Cut, ReadSeed, Sampling}, Arrival, Cells, Entry, Place, Shelf, START,
    };
    let px: Vec<u8> = (0..16 * 16 * 4).map(|i| (i * 7) as u8).collect();
    let rec = record::write_picture([16, 16], Sampling::Nearest, 0, Cut::Grid { cols: 1, rows: 1 }, &px);
    let mut h = exact_game_core::data::Hasher::new();
    h.bytes(&rec);
    let entry = Entry {
        handle: 9,
        digest: h.finish(),
        group: START,
        bytes: rec.len() as u32,
        kind: asset::Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0, 0],
        size: [16, 16],
        cells: Cells::Grid([1, 1]),
        keepers: 0,
    };
    let cat = catalogue::write(16, [1, 0], &[entry], &[]);
    for (seed, bound) in [
        (ReadSeed::WrittenWhole, Some(64)),
        (ReadSeed::WrittenWhole, None),
        (ReadSeed::DigestUnchecked, Some(64)),
    ] {
        let r = std::panic::catch_unwind(|| {
            let shelf = Shelf::default();
            let mut a = Arrival::begin(&shelf, cat.clone(), 128).unwrap();
            let mut out = format!("{:?}", a.record(entry.digest, rec.clone()));
            a.seed(seed);
            if let Some(b) = bound {
                a.bound(b);
            }
            for _ in 0..8 {
                let mut rows = 0;
                let r = a.step(&mut |_, rect: [u32; 4], _: &[u8]| rows += rect[3]);
                out += &format!(" {r:?}/{rows}");
                if r != Ok(false) {
                    break;
                }
            }
            out
        });
        println!("staging {seed:?} {bound:?} {}", r.unwrap_or_else(|_| "panic".into()));
    }
}

// FrameUnchecked changes only a shelf's find: a catalogue read with that
// seed still bounds a grid's frames, and the shelf's tall sheet can
// overflow u32 on either of two operations.
fn frame_unchecked() {
    for (cols, rows) in [(2, 2), (1, 2)] {
        frame_unchecked_grid(cols, rows);
    }
}
fn frame_unchecked_grid(cols: u32, rows: u32) {
    use asset::{
        catalogue, record::{self, Cut, ReadSeed, Sampling}, Arrival, Catalogue, Cells, Entry, Place, Shelf, NAMED, START,
    };
    let px: Vec<u8> = (0..16 * 16 * 4).map(|i| (i * 5) as u8).collect();
    let rec = record::write_picture([16, 16], Sampling::Nearest, 0, Cut::Grid { cols, rows }, &px);
    let mut h = exact_game_core::data::Hasher::new();
    h.bytes(&rec);
    let entry = Entry {
        handle: 9,
        digest: h.finish(),
        group: START,
        bytes: rec.len() as u32,
        kind: asset::Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0, 0],
        size: [16, 16],
        cells: Cells::Grid([cols, rows]),
        keepers: 0,
    };
    let cat = catalogue::write(16, [1, 0], &[entry], &[]);
    let frames = [0, 3, 4, 5, 7, 1 << 28, (1 << 29) - 1, 1 << 29, u32::MAX - 1, u32::MAX, NAMED | 1];
    let c = Catalogue::read_seeded(&cat, ReadSeed::FrameUnchecked).unwrap();
    for f in frames {
        println!("unchecked catalogue {cols} {f} {:?} {:?}", c.rect(&entry, f), c.frame(&entry, f));
    }
    for seed in [None, Some(ReadSeed::FrameUnchecked), Some(ReadSeed::RectsUnchecked), Some(ReadSeed::OwnAsArray)] {
        let shelf = Shelf::default();
        if let Some(s) = seed {
            shelf.seed(s);
        }
        let mut a = Arrival::begin(&shelf, cat.clone(), u32::MAX).unwrap();
        a.record(entry.digest, rec.clone()).unwrap();
        while a.step(&mut |_, _, _| ()) == Ok(false) {}
        for f in frames {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                format!("{:?} {:?}", shelf.find(9, f), shelf.placed(9, f))
            }));
            let text = r.unwrap_or_else(|p| format!("panic {:?}", p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned())));
            println!("unchecked shelf {cols} {seed:?} {f} {text}");
        }
    }
}
