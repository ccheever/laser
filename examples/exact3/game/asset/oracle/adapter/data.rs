// The core Reader owns the enclosing stream and any earlier schema.
// K supplies the slot table, wire values, field names, sizes and cursor.
use crate::{facts, k, Fact, Facts, Model, Picture, Rectangle, Sound};
use exact_game_core::data as d;
use std::sync::OnceLock;

type Result<T> = std::result::Result<T, d::DecodeError>;
struct Table {
    slots: Vec<d::Slot>,
    told: Vec<d::Told>,
    named: bool,
}
fn callbacks<T: d::Data>() -> (d::Slot, d::Told) {
    (
        d::Slot {
            tag: 0,
            name: "",
            shape: T::shape,
            skip: d::skip::<T>,
            default: None,
        },
        d::Told {
            unit: "",
            default: None,
            about: T::about,
        },
    )
}
fn table(kind: u32) -> &'static Table {
    static TABLES: [OnceLock<Table>; 9] = [const { OnceLock::new() }; 9];
    static NAMES: [[OnceLock<String>; 6]; 9] = [const { [const { OnceLock::new() }; 6] }; 9];
    TABLES[kind as usize].get_or_init(|| {
        let (mut slots, mut told) = (vec![], vec![]);
        let mut flags = [0; 3];
        for tag in 0.. {
            let (mut slot, info) = match k::ga_field(kind, tag).unwrap() {
                0 => break,
                1 => callbacks::<u8>(),
                2 => callbacks::<u32>(),
                3 => callbacks::<u64>(),
                4 => callbacks::<Picture>(),
                5 => callbacks::<Vec<Fact>>(),
                _ => unreachable!(),
            };
            let mut name = [0; 16];
            let n = k::ga_about(kind, tag, &mut flags, &mut name).unwrap();
            slot.tag = tag;
            slot.name = NAMES[kind as usize][tag as usize]
                .get_or_init(|| String::from_utf8(name[..n as usize].to_vec()).unwrap());
            slots.push(slot);
            told.push(info);
        }
        Table {
            slots,
            told,
            named: flags[0] != 0,
        }
    })
}
fn id(kind: u32) -> u64 {
    k::ga_schema(kind, &mut [0; 6]).unwrap()
}
fn prior(r: &d::Reader, kind: u32) -> bool {
    r.saved_fields(id(kind)).is_some()
        || match k::ga_field(kind, 0).unwrap() {
            4 => r.saved_fields(id(1)).is_some(),
            5 => r.saved_fields(id(7)).is_some(),
            _ => false,
        }
}
fn read(r: &mut d::Reader, kind: u32, skip: bool) -> Result<Vec<u64>> {
    let mut plan = [0; 3];
    let at = r.position();
    let code = if skip {
        k::ga_skip(kind, r.rest(), &mut plan)
    } else {
        k::ga_read_plan(kind, r.rest(), &mut plan)
    }
    .unwrap();
    let bytes = r.take(plan[0] as usize)?;
    let at = at + plan[1] as usize;
    match code {
        1 => return Err(d::DecodeError::End { at }),
        2 => {
            return Err(d::DecodeError::Invalid {
                at,
                what: "a count within the bytes",
            })
        }
        0 => {}
        _ => unreachable!(),
    }
    let mut values = vec![0; plan[2] as usize];
    if !skip {
        assert_eq!(k::ga_decode(kind, bytes, &mut values).unwrap(), 0);
    }
    Ok(values)
}
fn write(w: &mut d::Writer, kind: u32, values: &[u64]) {
    let len = k::ga_data_size(kind, values.len().try_into().unwrap()).unwrap();
    let mut bytes = vec![0; len as usize];
    assert_ne!(len, 0);
    assert_eq!(k::ga_data(kind, values, &mut bytes).unwrap(), len);
    w.raw(&bytes);
}
fn shape(kind: u32, name: &'static str) -> d::Shape {
    let mut buf = [0; 64];
    let n = k::ga_shape(kind, &mut buf).unwrap();
    let d::Shape::Record(mut record) =
        d::Shape::decode(&mut d::Reader::new(&buf[..n as usize])).unwrap()
    else {
        unreachable!()
    };
    record.name = d::shown(name);
    for (field, slot) in record.fields.iter_mut().zip(&table(kind).slots) {
        field.name = slot.name;
        field.shape = (slot.shape)();
    }
    d::Shape::Record(record)
}
macro_rules! wire {
    ($t:ident,$kind:literal,$name:literal,$inline:literal, [$($member:tt),*], $from:expr,$to:expr) => {
        impl d::Named for $t {const NAME:&'static str=$name;}
        impl d::SavedField for $t {const INLINE:bool=$inline;}
        impl d::Data for $t {
            fn encode(&self,w:&mut d::Writer){write(w,$kind,&($from)(self))}
            fn decode(r:&mut d::Reader)->Result<Self> {
                if prior(r,$kind){
                    let mut c=d::Cursor::default();
                    c.plan(r,id($kind),&table($kind).slots)?;
                    let v=Self{$($member:c.field(r)?),*};
                    c.finish(r);
                    return Ok(v)
                }
                Ok(($to)(&read(r,$kind,false)?))
            }
            fn skip(r:&mut d::Reader)->Result<()>{
                if prior(r,$kind){return d::step(r,id($kind),&table($kind).slots);}
                read(r,$kind,true).map(drop)
            }
            fn shape()->d::Shape{shape($kind,$name)}
            fn about()->d::About{
                let t=table($kind);
                d::About::Record(stringify!($t),d::Fields{
                    form:if t.named{d::Form::Named}else{d::Form::Positional},
                    fields:&t.told,marked:&d::DESCRIBED,
                })
            }
        }
    }
}
wire!(
    Picture,
    1,
    "exact.asset.picture",
    true,
    [0],
    |p: &Picture| [p.0],
    |v: &[u64]| Picture(v[0])
);
wire!(
    Sound,
    2,
    "exact.asset.sound",
    true,
    [0],
    |p: &Sound| [p.0],
    |v: &[u64]| Sound(v[0])
);
wire!(
    Model,
    5,
    "exact.asset.model",
    true,
    [0],
    |p: &Model| [p.0],
    |v: &[u64]| Model(v[0])
);
wire!(
    Rectangle,
    3,
    "exact.asset.rectangle",
    true,
    [picture, key],
    |p: &Rectangle| [p.picture.0, p.key as _],
    |v: &[u64]| Rectangle {
        picture: Picture(v[0]),
        key: v[1] as _
    }
);
wire!(
    Fact,
    7,
    "exact.asset.fact",
    true,
    [handle, asked, frames, width, height, ticks],
    facts::words,
    facts::fact
);
wire!(
    Facts,
    8,
    "exact.asset.facts",
    false,
    [rows],
    |p: &Facts| facts::values(p.rows()),
    facts::from_words
);
