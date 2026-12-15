// Match the engine's public reflection and field-evolution interfaces.
// Ordinary Cell and Layer payloads use the K codecs.
use crate::{k, Cell, Layer, Store};
use exact_game_core::data::{self, Data, DecodeError, Reader, Writer};

macro_rules! layout {
    ($ty:ident, $inline:expr, $( $tag:literal $name:ident $field:ty ),*) => {
        impl data::Named for $ty { const NAME: &'static str = stringify!($ty); }
        impl data::SavedField for $ty { const INLINE: bool = $inline; }
        impl $ty {
            const WIRE_ID: u64 = data::fnv1a(stringify!($ty).as_bytes());
            const SLOTS: &'static [data::Slot] = &[$(data::Slot {
                tag: $tag, name: stringify!($name), shape: <$field>::shape,
                skip: data::skip::<$field>, default: None
            }),*];
            fn record() -> data::Shape {
                data::Shape::Record(data::Record {
                    id: Self::WIRE_ID, name: stringify!($ty),
                    fields: data::fields(Self::SLOTS), retired: Default::default(),
                })
            }
            fn description() -> data::About {
                data::About::Record(stringify!($ty), data::Fields {
                    form: data::Form::Named, marked: &data::DESCRIBED,
                    fields: &[$(data::Told { default: None, unit: "", about: <$field>::about }),*],
                })
            }
        }
    };
}
layout!(Cell, true, 0 tile u16, 1 flags u8);
layout!(Layer, false, 0 chunks Store);

impl Data for Cell {
    fn encode(&self, w: &mut Writer) {
        let mut bytes = [0; 3];
        assert!(k::gt_cell_to(self.pack(), &mut bytes).unwrap());
        w.raw(&bytes)
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        if r.saved_fields(Self::WIRE_ID).is_some() {
            let mut cursor = data::Cursor::default();
            cursor.plan(r, Self::WIRE_ID, Self::SLOTS)?;
            let cell = Self {
                tile: cursor.field(r)?,
                flags: cursor.field(r)?,
            };
            cursor.finish(r);
            return Ok(cell);
        }
        Ok(Self::unpack(k::gt_cell_from(r.take(3)?).unwrap()))
    }
    fn shape() -> data::Shape {
        Self::record()
    }
    fn about() -> data::About {
        Self::description()
    }
    fn skip(r: &mut Reader) -> Result<(), DecodeError> {
        data::step(r, Self::WIRE_ID, Self::SLOTS)
    }
}
impl Data for Layer {
    fn encode(&self, w: &mut Writer) {
        self.chunks.encode(w)
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let mut cursor = data::Cursor::default();
        cursor.plan(r, Self::WIRE_ID, Self::SLOTS)?;
        let chunks = cursor.field(r)?;
        cursor.finish(r);
        Ok(Self { chunks })
    }
    fn shape() -> data::Shape {
        Self::record()
    }
    fn about() -> data::About {
        Self::description()
    }
    fn skip(r: &mut Reader) -> Result<(), DecodeError> {
        data::step(r, Self::WIRE_ID, Self::SLOTS)
    }
}
